import { randomBytes } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { Client } from 'pg';

const connectionString = process.env.DATABASE_URL;
if (!connectionString) throw new Error('DATABASE_URL is required.');
if (process.env.NODE_ENV === 'production') throw new Error('The local schema drift verifier cannot run in production.');
const baseUrl = new URL(connectionString);
if (!['localhost', '127.0.0.1', '::1'].includes(baseUrl.hostname)) throw new Error('Schema drift verification only accepts loopback PostgreSQL hosts.');
const databaseName = `taller_drift_${process.pid}_${randomBytes(4).toString('hex')}`;
const adminUrl = new URL(baseUrl);
adminUrl.pathname = '/postgres';
adminUrl.searchParams.delete('schema');
const admin = new Client({ connectionString: adminUrl.toString() });
let created = false;

const catalog = async (client: Client) => {
  const tables = await client.query(`SELECT table_name, column_name, data_type, udt_name, is_nullable, column_default, character_maximum_length, numeric_precision, numeric_scale, datetime_precision FROM information_schema.columns WHERE table_schema = 'public' AND table_name <> '_prisma_migrations' ORDER BY table_name, ordinal_position`);
  const constraints = await client.query(`SELECT conrelid::regclass::text AS relation, conname, contype, pg_get_constraintdef(oid, true) AS definition FROM pg_constraint WHERE connamespace = 'public'::regnamespace AND conrelid NOT IN (SELECT oid FROM pg_class WHERE relname = '_prisma_migrations' AND relnamespace = 'public'::regnamespace) ORDER BY relation, conname`);
  const indexes = await client.query(`SELECT tablename, indexname, indexdef FROM pg_indexes WHERE schemaname = 'public' AND tablename <> '_prisma_migrations' ORDER BY tablename, indexname`);
  const enums = await client.query(`SELECT t.typname AS type_name, e.enumlabel, e.enumsortorder FROM pg_type t JOIN pg_enum e ON e.enumtypid = t.oid JOIN pg_namespace n ON n.oid = t.typnamespace WHERE n.nspname = 'public' ORDER BY t.typname, e.enumsortorder`);
  return JSON.stringify({ columns: tables.rows, constraints: constraints.rows, indexes: indexes.rows, enums: enums.rows }, null, 2);
};

try {
  await admin.connect();
  await admin.query(`CREATE DATABASE "${databaseName}"`);
  created = true;
  const expectedUrl = new URL(baseUrl);
  expectedUrl.pathname = `/${databaseName}`;
  expectedUrl.searchParams.delete('schema');
  const expected = new Client({ connectionString: expectedUrl.toString() });
  await expected.connect();
  const migration = await readFile(resolve(import.meta.dirname, 'migrations/20261221000000_phase01_foundation/migration.sql'), 'utf8');
  await expected.query(migration);

  const actualUrl = new URL(baseUrl);
  actualUrl.searchParams.delete('schema');
  const actual = new Client({ connectionString: actualUrl.toString() });
  await actual.connect();
  try {
    const [actualCatalog, expectedCatalog] = await Promise.all([catalog(actual), catalog(expected)]);
    if (actualCatalog !== expectedCatalog) {
      const actualRows = JSON.parse(actualCatalog) as Record<string, unknown>;
      const expectedRows = JSON.parse(expectedCatalog) as Record<string, unknown>;
      const differences = Object.keys(expectedRows).filter((key) => JSON.stringify(actualRows[key]) !== JSON.stringify(expectedRows[key]));
      const extras = Object.keys(actualRows).filter((key) => !(key in expectedRows));
      throw new Error(`Schema drift detected in catalog groups: ${[...differences, ...extras].join(', ')}.`);
    }
    console.info('Schema catalog matches a clean application of the versioned migration (columns, constraints, indexes and enums).');
  } finally {
    await actual.end();
    await expected.end();
  }
} finally {
  if (created) {
    await admin.query('SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = $1', [databaseName]);
    await admin.query(`DROP DATABASE "${databaseName}"`);
  }
  await admin.end();
}
