import { config as loadDotEnv } from 'dotenv';
import { resolve } from 'node:path';
import { PrismaPg } from '@prisma/adapter-pg';
import { defineConfig } from 'prisma/config';

loadDotEnv({ path: resolve(import.meta.dirname, '../../.env') });

const schema = 'prisma/schema.prisma';
const migrations = { path: 'prisma/migrations', seed: 'tsx prisma/seed.ts' };
const databaseUrl = process.env.DATABASE_URL ?? 'postgresql://taller:taller_local@127.0.0.1:5432/taller_pro?schema=public';

// CI uses Prisma's stable Rust schema engine. This sandbox cannot access binaries.prisma.sh;
// the JS schema engine is retained locally for generation/validation, with SQL runner fallback for migrations.
export default defineConfig(
  process.env.PRISMA_SCHEMA_ENGINE === 'classic'
    ? { schema, migrations, engine: 'classic', datasource: { url: databaseUrl } }
    : {
        schema,
        migrations,
        engine: 'js',
        experimental: { adapter: true },
        adapter: async () => new PrismaPg({ connectionString: databaseUrl }),
      },
);
