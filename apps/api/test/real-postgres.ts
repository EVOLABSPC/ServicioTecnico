import { randomBytes } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { Client } from 'pg';
import type { Express } from 'express';
import { PrismaClient } from '@prisma/client';
import { PERMISSIONS } from '@taller-pro/shared';
import { createApp } from '../src/http/app.js';
import { loadEnvironment } from '../src/infrastructure/config/env.js';
import { createDatabase } from '../src/infrastructure/database/prisma.js';
import { getTestAdminUrl } from './database-safety.js';

export type RealPostgresTestContext = {
  app: Express;
  database: PrismaClient;
  workshopId: string;
  ownerRoleId: string;
  technicianRoleId: string;
  cleanup: () => Promise<void>;
};

export const createRealPostgresTestContext = async (): Promise<RealPostgresTestContext> => {
  const adminUrl = getTestAdminUrl();
  adminUrl.searchParams.delete('schema');
  const databaseName = `tst_${process.pid}_${randomBytes(5).toString('hex')}`;
  const admin = new Client({ connectionString: adminUrl.toString() });
  await admin.connect();
  await admin.query(`CREATE DATABASE "${databaseName}"`);
  const testUrl = new URL(adminUrl);
  testUrl.pathname = `/${databaseName}`;
  const testConnection = new Client({ connectionString: testUrl.toString() });
  await testConnection.connect();
  const migration = await readFile(resolve(process.cwd(), 'prisma/migrations/20261221000000_phase01_foundation/migration.sql'), 'utf8');
  try {
    await testConnection.query(migration);
  } catch (error) {
    await testConnection.end();
    await admin.query(`DROP DATABASE "${databaseName}"`);
    await admin.end();
    throw error;
  }
  await testConnection.end();
  const environment = loadEnvironment({
    ...process.env,
    DATABASE_URL: testUrl.toString(),
    NODE_ENV: 'test',
    API_PORT: '4001',
    WEB_ORIGIN: 'http://localhost:5173',
    ACCESS_TOKEN_SECRET: 'integration-test-secret-long-enough-to-pass-32-chars',
  });
  const database = createDatabase(environment.DATABASE_URL, false);
  await database.$connect();
  const workshop = await database.workshop.create({ data: { name: 'Taller de integración' } });
  for (const permissionCode of PERMISSIONS) {
    await database.permission.create({ data: { code: permissionCode, description: permissionCode } });
  }
  const ownerRole = await database.role.create({ data: { code: 'OWNER', name: 'Propietario' } });
  const technicianRole = await database.role.create({ data: { code: 'TECHNICIAN', name: 'Técnico' } });
  await database.rolePermission.createMany({ data: PERMISSIONS.map((permissionCode) => ({ roleId: ownerRole.id, permissionCode })) });
  await database.rolePermission.createMany({
    data: ['dashboard:read', 'orders:read'].map((permissionCode) => ({ roleId: technicianRole.id, permissionCode })),
  });

  return {
    app: createApp(environment, database),
    database,
    workshopId: workshop.id,
    ownerRoleId: ownerRole.id,
    technicianRoleId: technicianRole.id,
    cleanup: async () => {
      await database.$disconnect();
      await admin.query('SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = $1', [databaseName]);
      await admin.query(`DROP DATABASE "${databaseName}"`);
      await admin.end();
    },
  };
};
