import { createHash } from 'node:crypto';
import bcrypt from 'bcryptjs';
import { Router, type Request, type Response } from 'express';
import { rateLimit } from 'express-rate-limit';
import type { PrismaClient } from '@prisma/client';
import { ChangePasswordSchema, LoginSchema, SetupOwnerSchema } from '@taller-pro/shared';
import type { Environment } from '../../infrastructure/config/env.js';
import { HttpError } from '../errors.js';
import { requireAuth, requireCsrf, requireTrustedOrigin } from '../middleware/auth.js';
import { createInitialOwner, issueSession, rotateRefreshToken, revokeRefreshToken, verifyPassword, hashPassword } from '../../application/auth-service.js';

const refreshCookieName = 'refreshToken';
const csrfCookieName = 'csrfToken';
const dummyPasswordHash = bcrypt.hashSync('not-a-real-password-for-timing-equalization', 12);

const requestMeta = (request: Request) => ({
  ipAddress: request.ip,
  requestId: String(request.id ?? ''),
  userAgent: request.get('user-agent') ?? undefined,
});

const cookieOptions = (environment: Environment) => ({
  httpOnly: true,
  secure: environment.NODE_ENV === 'production',
  sameSite: 'lax' as const,
  path: '/api/v1/auth',
});

const setSessionCookies = (response: Response, environment: Environment, refreshToken: string, csrfToken: string) => {
  const maxAge = environment.REFRESH_TOKEN_TTL_DAYS * 86_400_000;
  response.cookie(refreshCookieName, refreshToken, { ...cookieOptions(environment), maxAge });
  response.cookie(csrfCookieName, csrfToken, {
    httpOnly: false,
    secure: environment.NODE_ENV === 'production',
    sameSite: 'lax',
    path: '/',
    maxAge,
  });
};

const clearSessionCookies = (response: Response, environment: Environment) => {
  response.clearCookie(refreshCookieName, cookieOptions(environment));
  response.clearCookie(csrfCookieName, { secure: environment.NODE_ENV === 'production', sameSite: 'lax', path: '/' });
};

const csrfIfRefreshCookie: import('express').RequestHandler = (request, response, next) => {
  if (!request.cookies?.[refreshCookieName]) return next();
  return requireCsrf(request, response, next);
};

export const createAuthRouter = (environment: Environment, database: PrismaClient): Router => {
  const router = Router();
  const trustedOrigin = requireTrustedOrigin(environment.WEB_ORIGIN, environment.NODE_ENV !== 'production');
  const setupByIp = rateLimit({ windowMs: 15 * 60_000, limit: 5, standardHeaders: 'draft-8', legacyHeaders: false });
  const byIp = rateLimit({ windowMs: 15 * 60_000, limit: 30, standardHeaders: 'draft-8', legacyHeaders: false });
  const byAccount = rateLimit({
    windowMs: 15 * 60_000,
    limit: 8,
    standardHeaders: 'draft-8',
    legacyHeaders: false,
    keyGenerator: (request) => createHash('sha256').update(String(request.body?.email ?? '').trim().toLowerCase()).digest('hex'),
  });

  router.get('/setup-status', async (_request, response, next) => {
    try {
      const configured = await database.user.count();
      response.json({ setupRequired: configured === 0 });
    } catch (error) { next(error); }
  });

  router.post('/setup', trustedOrigin, setupByIp, async (request, response, next) => {
    try {
      const input = SetupOwnerSchema.parse(request.body);
      const owner = await createInitialOwner(database, input, requestMeta(request));
      const credentials = await issueSession(database, owner, environment, requestMeta(request));
      setSessionCookies(response, environment, credentials.refreshToken, credentials.csrfToken);
      response.status(201).json({ user: owner, accessToken: credentials.accessToken });
    } catch (error) {
      next(error);
    }
  });

  router.post('/login', trustedOrigin, byIp, byAccount, async (request, response, next) => {
    try {
      const input = LoginSchema.parse(request.body);
      const user = await database.user.findFirst({ where: { email: input.email, deletedAt: null } });
      const passwordHash = user?.passwordHash ?? dummyPasswordHash;
      const validPassword = await verifyPassword(input.password, passwordHash);
      if (!user || !validPassword || !user.active) {
        throw new HttpError(401, 'INVALID_CREDENTIALS', 'El correo o la contraseña no son correctos.');
      }
      await database.user.update({ where: { id: user.id }, data: { lastLoginAt: new Date() } });
      const credentials = await issueSession(database, user, environment, requestMeta(request));
      setSessionCookies(response, environment, credentials.refreshToken, credentials.csrfToken);
      response.json({ user: { id: user.id, name: user.name, email: user.email, mustChangePassword: user.mustChangePassword }, accessToken: credentials.accessToken });
    } catch (error) {
      next(error);
    }
  });

  router.post('/refresh', trustedOrigin, requireCsrf, async (request, response, next) => {
    try {
      const rawRefreshToken = request.cookies?.[refreshCookieName];
      if (typeof rawRefreshToken !== 'string') throw new HttpError(401, 'INVALID_SESSION', 'La sesión venció. Iniciá sesión nuevamente.');
      const result = await rotateRefreshToken(database, rawRefreshToken, environment, requestMeta(request));
      if (result.kind !== 'rotated') {
        clearSessionCookies(response, environment);
        throw new HttpError(401, 'INVALID_SESSION', 'La sesión venció. Iniciá sesión nuevamente.');
      }
      setSessionCookies(response, environment, result.credentials.refreshToken, result.credentials.csrfToken);
      response.json({ user: result.user, accessToken: result.credentials.accessToken });
    } catch (error) {
      next(error);
    }
  });

  router.post('/logout', trustedOrigin, csrfIfRefreshCookie, async (request, response, next) => {
    try {
      const rawRefreshToken = request.cookies?.[refreshCookieName];
      await revokeRefreshToken(database, typeof rawRefreshToken === 'string' ? rawRefreshToken : undefined);
      clearSessionCookies(response, environment);
      response.status(204).end();
    } catch (error) {
      next(error);
    }
  });

  router.get('/me', requireAuth(database, environment.ACCESS_TOKEN_SECRET), (request, response) => {
    const user = request.auth;
    if (!user) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
    response.json({ user: { id: user.userId, name: user.name, email: user.email, mustChangePassword: user.mustChangePassword }, permissions: user.permissions });
  });

  router.post('/change-password', trustedOrigin, requireCsrf, requireAuth(database, environment.ACCESS_TOKEN_SECRET), async (request, response, next) => {
    try {
      const input = ChangePasswordSchema.parse(request.body);
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const user = await database.user.findUnique({ where: { id: auth.userId } });
      if (!user || !await verifyPassword(input.currentPassword, user.passwordHash)) {
        throw new HttpError(400, 'CURRENT_PASSWORD_INVALID', 'La contraseña actual no es correcta.');
      }
      const passwordHash = await hashPassword(input.newPassword);
      await database.$transaction(async (transaction) => {
        await transaction.user.update({ where: { id: user.id }, data: { passwordHash, mustChangePassword: false } });
        await transaction.refreshToken.updateMany({ where: { userId: user.id, revokedAt: null }, data: { revokedAt: new Date() } });
        await transaction.auditLog.create({
          data: { workshopId: user.workshopId, actorId: user.id, action: 'PASSWORD_CHANGED', entity: 'User', entityId: user.id, before: { mustChangePassword: user.mustChangePassword }, after: { mustChangePassword: false }, ipAddress: request.ip ?? null, requestId: String(request.id ?? '') },
        });
      });
      clearSessionCookies(response, environment);
      response.status(204).end();
    } catch (error) {
      next(error);
    }
  });

  return router;
};
