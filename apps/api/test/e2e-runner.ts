import { spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { Client } from 'pg';
import { getTestAdminUrl } from './database-safety.js';

const root = resolve(import.meta.dirname, '../../..');
const base = getTestAdminUrl();
const databaseName = `taller_e2e_${process.pid}_${randomBytes(4).toString('hex')}`;
const apiPort = '4001';
const webPort = '5174';
const adminUrl = new URL(base);
adminUrl.pathname = '/postgres';
adminUrl.searchParams.delete('schema');
const admin = new Client({ connectionString: adminUrl.toString() });
let databaseCreated = false;
let adminConnected = false;

const run = (command: string, args: string[], env: NodeJS.ProcessEnv): Promise<number> => new Promise((resolveRun, reject) => {
  const child = spawn(command, args, { cwd: root, env, stdio: 'inherit' });
  child.once('error', reject);
  child.once('exit', (code) => resolveRun(code ?? 1));
});

try {
  await admin.connect();
  adminConnected = true;
  await admin.query(`CREATE DATABASE "${databaseName}"`);
  databaseCreated = true;
  const testUrl = new URL(base);
  testUrl.pathname = `/${databaseName}`;
  testUrl.searchParams.delete('schema');
  const testConnection = new Client({ connectionString: testUrl.toString() });
  await testConnection.connect();
  const migration = await readFile(resolve(root, 'apps/api/prisma/migrations/20261221000000_phase01_foundation/migration.sql'), 'utf8');
  await testConnection.query(migration);
  await testConnection.end();

  const testEnvironment = {
    ...process.env,
    DATABASE_URL: testUrl.toString(),
    NODE_ENV: 'test',
    API_PORT: apiPort,
    WEB_ORIGIN: `http://localhost:${webPort}`,
    ACCESS_TOKEN_SECRET: 'test-only-secret-that-is-at-least-32-characters',
  };
  const seedStatus = await run('pnpm', ['--filter', '@taller-pro/api', 'seed:bootstrap'], testEnvironment);
  if (seedStatus !== 0) throw new Error(`PostgreSQL bootstrap seed failed with exit code ${seedStatus}.`);
  const productionGuardStatus = await run('pnpm', ['--filter', '@taller-pro/api', 'demo:seed'], { ...testEnvironment, NODE_ENV: 'production', ENABLE_DEMO_DATA: '1' });
  if (productionGuardStatus === 0) throw new Error('Demo data command unexpectedly succeeded in production mode.');
  const demoEnvironment = { ...testEnvironment, ENABLE_DEMO_DATA: '1' };
  for (let attempt = 0; attempt < 2; attempt += 1) {
    const demoSeedStatus = await run('pnpm', ['--filter', '@taller-pro/api', 'demo:seed'], demoEnvironment);
    if (demoSeedStatus !== 0) throw new Error(`PostgreSQL demo seed failed with exit code ${demoSeedStatus}.`);
  }
  const verification = new Client({ connectionString: testUrl.toString() });
  await verification.connect();
  const seededOrders = await verification.query('SELECT count(*) FROM work_orders WHERE "isDemo" = true');
  const seededCustomers = await verification.query('SELECT count(*) FROM customers WHERE "isDemo" = true');
  if (seededOrders.rows[0]?.count !== '1' || seededCustomers.rows[0]?.count !== '1') throw new Error('Demo seed did not create the expected explicitly marked rows.');
  await verification.end();
  const purgeStatus = await run('pnpm', ['--filter', '@taller-pro/api', 'demo:purge'], demoEnvironment);
  if (purgeStatus !== 0) throw new Error(`PostgreSQL demo purge failed with exit code ${purgeStatus}.`);
  const purgeVerification = new Client({ connectionString: testUrl.toString() });
  await purgeVerification.connect();
  const remaining = await purgeVerification.query('SELECT (SELECT count(*) FROM work_orders WHERE "isDemo" = true)::text AS orders, (SELECT count(*) FROM devices WHERE "isDemo" = true)::text AS devices, (SELECT count(*) FROM customers WHERE "isDemo" = true)::text AS customers');
  await purgeVerification.end();
  if (remaining.rows[0]?.orders !== '0' || remaining.rows[0]?.devices !== '0' || remaining.rows[0]?.customers !== '0') throw new Error('Demo purge left unreferenced marked records behind.');

  const testStatus = await run('pnpm', ['--filter', '@taller-pro/web', 'exec', 'playwright', 'test'], {
    ...testEnvironment,
    E2E_API_PORT: apiPort,
    E2E_WEB_PORT: webPort,
    E2E_DATABASE_URL: testUrl.toString(),
  });
  if (testStatus !== 0) process.exitCode = testStatus;
} finally {
  if (adminConnected && databaseCreated) {
    await admin.query('SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = $1', [databaseName]);
    await admin.query(`DROP DATABASE "${databaseName}"`);
  }
  await admin.end();
}
