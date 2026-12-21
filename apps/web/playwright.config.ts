import { defineConfig, devices } from '@playwright/test';
import chromium, { inflate, setupLambdaEnvironment } from '@sparticuz/chromium';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';

const packageDirectory = resolve(dirname(fileURLToPath(import.meta.resolve('@sparticuz/chromium'))), '..');
await inflate(join(packageDirectory, 'bin', 'al2023.tar.br'));
setupLambdaEnvironment(join(tmpdir(), 'al2023', 'lib'));
const browserExecutable = await chromium.executablePath();
const databaseUrl = process.env.E2E_DATABASE_URL;
if (!databaseUrl) throw new Error('Refusing to run browser E2E directly; use pnpm test:e2e so the runner creates and removes an isolated PostgreSQL database.');
const e2eDatabaseName = decodeURIComponent(new URL(databaseUrl).pathname.replace(/^\/+/, '')).toLowerCase();
if (!/^taller_e2e_[a-z0-9_]+$/.test(e2eDatabaseName)) throw new Error('E2E_DATABASE_URL must point to a runner-created temporary taller_e2e_* database.');
if (process.env.DATABASE_URL && process.env.DATABASE_URL !== databaseUrl) throw new Error('Refusing E2E because DATABASE_URL differs from the isolated E2E_DATABASE_URL.');
const apiPort = process.env.E2E_API_PORT ?? '4000';
const webPort = process.env.E2E_WEB_PORT ?? '5173';
const commonTestEnvironment = {
  DATABASE_URL: databaseUrl,
  NODE_ENV: 'test',
  API_PORT: apiPort,
  WEB_ORIGIN: `http://localhost:${webPort}`,
  VITE_API_PROXY_TARGET: `http://127.0.0.1:${apiPort}`,
  ACCESS_TOKEN_SECRET: 'test-only-secret-that-is-at-least-32-characters',
};

export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  use: {
    baseURL: `http://localhost:${webPort}`,
    ...devices['Desktop Chrome'],
    launchOptions: { executablePath: browserExecutable, args: chromium.args },
  },
  webServer: [
    {
      command: 'pnpm --filter @taller-pro/api dev',
      url: `http://localhost:${apiPort}/health`,
      reuseExistingServer: !process.env.CI,
      timeout: 60_000,
      env: commonTestEnvironment,
    },
    {
      command: `pnpm dev -- --host 127.0.0.1 --port ${webPort}`,
      url: `http://localhost:${webPort}`,
      reuseExistingServer: !process.env.CI,
      timeout: 60_000,
      env: commonTestEnvironment,
    },
  ],
});
