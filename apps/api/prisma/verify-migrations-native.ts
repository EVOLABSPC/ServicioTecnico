import { randomUUID } from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import { config as loadDotEnv } from 'dotenv';
import { Client } from 'pg';
import { resolve } from 'node:path';

const apiRoot = resolve(import.meta.dirname, '..');
const repositoryRoot = resolve(apiRoot, '../..');
loadDotEnv({ path: resolve(repositoryRoot, '.env') });

const adminUrl = new URL(process.env.NATIVE_VERIFY_ADMIN_URL ?? process.env.DATABASE_URL ?? 'postgresql://taller:taller_local@127.0.0.1:5432/taller_pro?schema=public');
adminUrl.pathname = '/postgres';
adminUrl.searchParams.delete('schema');
if (!['postgres:', 'postgresql:'].includes(adminUrl.protocol)) throw new Error('Native migration verification requires PostgreSQL.');
if (!['localhost', '127.0.0.1', '::1', 'postgres'].includes(adminUrl.hostname)) {
  throw new Error('Native migration verification only accepts loopback Docker or the CI postgres service host.');
}

const suffix = `${process.pid}_${randomUUID().replaceAll('-', '').slice(0, 10)}`;
const targetDatabase = `taller_native_${suffix}`;
const shadowDatabase = `taller_shadow_${suffix}`;
const targetUrl = new URL(adminUrl);
targetUrl.pathname = `/${targetDatabase}`;
targetUrl.searchParams.set('schema', 'public');
const shadowUrl = new URL(adminUrl);
shadowUrl.pathname = `/${shadowDatabase}`;
shadowUrl.searchParams.set('schema', 'public');

const run = (command: string, args: string[], env: NodeJS.ProcessEnv = process.env): Promise<void> => new Promise((resolveRun, reject) => {
  const child = spawn(command, args, { cwd: apiRoot, env, stdio: 'inherit' });
  child.once('error', reject);
  child.once('exit', (code) => code === 0 ? resolveRun() : reject(new Error(`${command} ${args.join(' ')} exited with code ${code ?? 1}.`)));
});

const waitForPostgres = async (): Promise<Client> => {
  let lastError: unknown;
  for (let attempt = 0; attempt < 45; attempt += 1) {
    const client = new Client({ connectionString: adminUrl.toString(), connectionTimeoutMillis: 1500 });
    try {
      await client.connect();
      await client.query('SELECT 1');
      return client;
    } catch (error) {
      lastError = error;
      await client.end().catch(() => undefined);
      await new Promise((resolveWait) => setTimeout(resolveWait, 1000));
    }
  }
  throw new Error(`PostgreSQL did not become ready: ${lastError instanceof Error ? lastError.message : 'connection failed'}`);
};

if (process.env.NATIVE_VERIFY_SKIP_DOCKER !== '1') {
  console.info('Starting the repository PostgreSQL Docker service (it will be left running).');
  const compose = spawnSync('docker', ['compose', 'up', '-d', 'postgres'], { cwd: repositoryRoot, stdio: 'inherit' });
  if (compose.error) throw compose.error;
  if (compose.status !== 0) throw new Error(`docker compose up failed with exit code ${compose.status ?? 1}.`);
}

let admin: Client | undefined;
let targetCreated = false;
let shadowCreated = false;
try {
  admin = await waitForPostgres();
  await admin.query(`CREATE DATABASE "${targetDatabase}"`);
  targetCreated = true;
  await admin.query(`CREATE DATABASE "${shadowDatabase}"`);
  shadowCreated = true;

  const commandEnvironment: NodeJS.ProcessEnv = {
    ...process.env,
    DATABASE_URL: targetUrl.toString(),
    SHADOW_DATABASE_URL: shadowUrl.toString(),
    PRISMA_SCHEMA_ENGINE: 'classic',
    NODE_ENV: process.env.NODE_ENV === 'production' ? 'test' : (process.env.NODE_ENV ?? 'test'),
  };

  console.info('1/5 prisma migrate deploy (fresh target database)');
  await run('pnpm', ['exec', 'prisma', 'migrate', 'deploy'], commandEnvironment);
  console.info('2/5 prisma migrate status');
  await run('pnpm', ['exec', 'prisma', 'migrate', 'status'], commandEnvironment);
  console.info('3/5 prisma migrate diff (migrations versus Prisma schema, isolated shadow database)');
  await run('pnpm', [
    'exec', 'prisma', 'migrate', 'diff',
    '--from-migrations', 'prisma/migrations',
    '--to-schema-datamodel', 'prisma/schema.prisma',
    '--shadow-database-url', shadowUrl.toString(),
    '--exit-code',
  ], commandEnvironment);
  console.info('4/5 bootstrap seed (first run)');
  await run('pnpm', ['run', 'seed:bootstrap'], commandEnvironment);
  console.info('5/5 bootstrap seed (idempotence run)');
  await run('pnpm', ['run', 'seed:bootstrap'], commandEnvironment);
  console.info('Native migration verification passed.');
} finally {
  if (admin) {
    for (const [name, created] of [[shadowDatabase, shadowCreated], [targetDatabase, targetCreated]] as const) {
      if (!created) continue;
      await admin.query('SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = $1', [name]);
      await admin.query(`DROP DATABASE "${name}"`);
    }
    await admin.end();
  }
}
