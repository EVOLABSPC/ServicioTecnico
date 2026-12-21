import { randomUUID } from 'node:crypto';
import cors from 'cors';
import cookieParser from 'cookie-parser';
import express, { type Express } from 'express';
import helmet from 'helmet';
import { pinoHttp } from 'pino-http';
import type { Environment } from '../infrastructure/config/env.js';
import type { PrismaClient } from '@prisma/client';
import { errorHandler, HttpError } from './errors.js';
import { createAuthRouter } from './routes/auth-routes.js';
import { createUserRouter } from './routes/user-routes.js';
import { createWorkspaceRouter } from './routes/workspace-routes.js';

export const createApp = (environment: Environment, database: PrismaClient): Express => {
  const app = express();
  app.disable('x-powered-by');
  app.use(helmet());
  app.use(cors({ origin: environment.WEB_ORIGIN, credentials: true }));
  app.use(express.json({ limit: '1mb' }));
  app.use(cookieParser());
  app.use(pinoHttp({ genReqId: () => randomUUID(), redact: ['req.headers.authorization', 'req.headers.cookie', 'res.headers["set-cookie"]'] }));

  app.get('/health', async (_request, response, next) => {
    try {
      await database.$queryRaw`SELECT 1`;
      response.json({ status: 'ok', database: 'ok' });
    } catch {
      next(new HttpError(503, 'DATABASE_UNAVAILABLE', 'La base de datos no está disponible.'));
    }
  });
  app.get('/api/v1', (_request, response) => response.json({ service: 'taller-pro-api', version: 1 }));
  app.use('/api/v1/auth', createAuthRouter(environment, database));
  app.use('/api/v1/users', createUserRouter(environment, database));
  app.use('/api/v1', createWorkspaceRouter(environment, database));
  app.use((_request, _response, next) => next(new HttpError(404, 'NOT_FOUND', 'No se encontró el recurso.')));
  app.use(errorHandler);
  return app;
};
