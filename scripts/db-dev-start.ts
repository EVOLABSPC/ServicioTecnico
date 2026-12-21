import EmbeddedPostgres from 'embedded-postgres';
import { config } from 'dotenv';
import { access } from 'node:fs/promises';
import { resolve } from 'node:path';

config({ path: resolve(import.meta.dirname, '../.env') });
const connectionUrl = new URL(process.env.DATABASE_URL ?? 'postgresql://taller:taller_local@localhost:5432/taller_pro');
if (connectionUrl.protocol !== 'postgresql:' && connectionUrl.protocol !== 'postgres:') {
  throw new Error('DATABASE_URL must use PostgreSQL for db:dev:start.');
}
const port = Number(connectionUrl.port || '5432');
const user = decodeURIComponent(connectionUrl.username);
const password = decodeURIComponent(connectionUrl.password);
const databaseName = decodeURIComponent(connectionUrl.pathname.replace(/^\//, '').split('/')[0] ?? '');
if (!user || !databaseName) throw new Error('DATABASE_URL must include a PostgreSQL username and database name.');

const databaseDir = resolve(import.meta.dirname, '../.local/postgres-dev');
const postgres = new EmbeddedPostgres({
  databaseDir,
  port,
  user,
  password,
  authMethod: 'scram-sha-256',
  persistent: true,
  autoRehydrateSymlinks: true,
  onLog: (message) => process.stdout.write(message),
  onError: (error) => console.error(error),
});

try {
  await access(resolve(databaseDir, 'PG_VERSION'));
} catch {
  await postgres.initialise();
}
await postgres.start();
const client = postgres.getPgClient('postgres', connectionUrl.hostname || 'localhost');
await client.connect();
const result = await client.query('SELECT 1 FROM pg_database WHERE datname = $1', [databaseName]);
await client.end();
if (result.rowCount === 0) await postgres.createDatabase(databaseName);
console.info(`Embedded PostgreSQL is ready at ${connectionUrl.hostname}:${port}/${databaseName}.`);
await new Promise<void>(() => {});
