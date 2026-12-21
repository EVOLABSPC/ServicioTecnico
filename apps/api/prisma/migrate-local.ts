import { config as loadDotEnv } from 'dotenv';
import { createHash, randomUUID } from 'node:crypto';
import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { Client } from 'pg';

loadDotEnv({ path: resolve(import.meta.dirname, '../../.env') });
const connectionString = process.env.DATABASE_URL;
if (!connectionString) throw new Error('DATABASE_URL is required.');
if (process.env.NODE_ENV === 'production') throw new Error('The local SQL migration runner is disabled in production.');
const url = new URL(connectionString);
if (!['localhost', '127.0.0.1', '::1'].includes(url.hostname)) {
  throw new Error('The local SQL migration runner only accepts loopback PostgreSQL hosts.');
}

const migrationsDir = resolve(import.meta.dirname, 'migrations');
const client = new Client({ connectionString });
await client.connect();
try {
  await client.query('SELECT pg_advisory_lock(72707369)');
  await client.query(`
    CREATE TABLE IF NOT EXISTS "_prisma_migrations" (
      "id" VARCHAR(36) NOT NULL PRIMARY KEY,
      "checksum" VARCHAR(64) NOT NULL,
      "finished_at" TIMESTAMPTZ,
      "migration_name" VARCHAR(255) NOT NULL,
      "logs" TEXT,
      "rolled_back_at" TIMESTAMPTZ,
      "started_at" TIMESTAMPTZ NOT NULL DEFAULT now(),
      "applied_steps_count" INTEGER NOT NULL DEFAULT 0
    )
  `);
  await client.query('CREATE INDEX IF NOT EXISTS "_prisma_migrations_rolled_back_at_idx" ON "_prisma_migrations"("rolled_back_at")');
  const names = (await readdir(migrationsDir, { withFileTypes: true }))
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();

  for (const name of names) {
    const sql = await readFile(resolve(migrationsDir, name, 'migration.sql'), 'utf8');
    const checksum = createHash('sha256').update(sql).digest('hex');
    const existing = await client.query<{ checksum: string; finished_at: Date | null; rolled_back_at: Date | null }>(
      'SELECT checksum, finished_at, rolled_back_at FROM "_prisma_migrations" WHERE migration_name = $1 ORDER BY started_at DESC LIMIT 1',
      [name],
    );
    const applied = existing.rows[0];
    if (applied) {
      if (applied.checksum !== checksum) throw new Error(`Checksum mismatch for applied migration ${name}.`);
      if (applied.finished_at && !applied.rolled_back_at) {
        console.info(`Already applied: ${name}`);
        continue;
      }
      throw new Error(`Migration ${name} has a non-finished history row; inspect it before retrying.`);
    }

    await client.query('BEGIN');
    try {
      await client.query(
        'INSERT INTO "_prisma_migrations" (id, checksum, migration_name) VALUES ($1, $2, $3)',
        [randomUUID(), checksum, name],
      );
      await client.query(sql);
      await client.query(
        'UPDATE "_prisma_migrations" SET finished_at = now(), applied_steps_count = 1 WHERE migration_name = $1 AND finished_at IS NULL',
        [name],
      );
      await client.query('COMMIT');
      console.info(`Applied: ${name}`);
    } catch (error) {
      await client.query('ROLLBACK');
      throw error;
    }
  }
  console.info(`Local migrations complete (${names.length} migration(s)).`);
} finally {
  await client.query('SELECT pg_advisory_unlock(72707369)').catch(() => undefined);
  await client.end();
}
