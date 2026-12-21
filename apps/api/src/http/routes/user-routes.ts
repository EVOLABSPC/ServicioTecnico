import { Router } from 'express';
import type { PrismaClient } from '@prisma/client';
import { CreateUserSchema, UpdateUserSchema } from '@taller-pro/shared';
import { createManagedUser, listUsers, updateManagedUser } from '../../application/users-service.js';
import type { Environment } from '../../infrastructure/config/env.js';
import { HttpError } from '../errors.js';
import { idempotencyKey } from '../middleware/idempotency.js';
import { requireAuth, requirePermission } from '../middleware/auth.js';

export const createUserRouter = (environment: Environment, database: PrismaClient): Router => {
  const router = Router();
  const authenticate = requireAuth(database, environment.ACCESS_TOKEN_SECRET);

  router.get('/', authenticate, requirePermission('users:read'), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      response.json({ users: await listUsers(database, auth.workshopId) });
    } catch (error) {
      next(error);
    }
  });

  router.post('/', authenticate, requirePermission('users:manage'), idempotencyKey(database, environment.ACCESS_TOKEN_SECRET), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const input = CreateUserSchema.parse(request.body);
      const user = await createManagedUser(database, auth, input, {
        ipAddress: request.ip,
        requestId: String(request.id ?? ''),
      });
      response.status(201).json({ user });
    } catch (error) {
      next(error);
    }
  });

  router.patch('/:id', authenticate, requirePermission('users:manage'), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const input = UpdateUserSchema.parse(request.body);
      const user = await updateManagedUser(database, auth, Array.isArray(request.params.id) ? request.params.id[0] ?? '' : request.params.id ?? '', input, {
        ipAddress: request.ip,
        requestId: String(request.id ?? ''),
      });
      response.json({ user });
    } catch (error) {
      next(error);
    }
  });

  return router;
};
