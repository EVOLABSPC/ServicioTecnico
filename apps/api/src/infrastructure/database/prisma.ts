import { PrismaClient } from '@prisma/client';
import { PrismaPg } from '@prisma/adapter-pg';

export const createDatabase = (connectionString: string, development = false) =>
  new PrismaClient({
    adapter: new PrismaPg({ connectionString }),
    log: development ? ['warn', 'error'] : ['error'],
  });
