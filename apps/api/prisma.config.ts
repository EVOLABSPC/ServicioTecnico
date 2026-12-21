import { config as loadDotEnv } from 'dotenv';
import { resolve } from 'node:path';
import { defineConfig } from 'prisma/config';

loadDotEnv({ path: resolve(import.meta.dirname, '../../.env') });

const schema = 'prisma/schema.prisma';
const migrations = { path: 'prisma/migrations', seed: 'tsx prisma/seed.ts' };
const databaseUrl = process.env.DATABASE_URL ?? 'postgresql://taller:taller_local@127.0.0.1:5432/taller_pro?schema=public';

// Prisma CLI migrations deliberately use the stable Rust schema engine. The
// application Prisma Client may still use engineType=client with PrismaPg.
export default defineConfig({
  schema,
  migrations,
  engine: 'classic',
  datasource: { url: databaseUrl },
});
