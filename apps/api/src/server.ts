import { createApp } from './http/app.js';
import { loadEnvironment } from './infrastructure/config/env.js';
import { createDatabase } from './infrastructure/database/prisma.js';

const environment = loadEnvironment();
const prisma = createDatabase(environment.DATABASE_URL, environment.NODE_ENV === 'development');
const app = createApp(environment, prisma);
const server = app.listen(environment.API_PORT, '0.0.0.0', () => {
  console.info(`Taller Pro API listening on port ${environment.API_PORT}`);
});

const shutdown = async () => {
  server.close(async () => {
    await prisma.$disconnect();
    process.exit(0);
  });
};
process.on('SIGTERM', shutdown);
process.on('SIGINT', shutdown);
