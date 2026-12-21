import { timingSafeEqual } from 'node:crypto';
import type { RequestHandler } from 'express';
import type { Permission } from '@taller-pro/shared';
import type { PrismaClient } from '@prisma/client';
import { HttpError } from '../errors.js';
import { verifyAccessToken } from '../../application/auth-service.js';
import type { AuthContext } from '../auth-context.js';

export const requireAuth = (database: PrismaClient, secret: string): RequestHandler => async (request, _response, next) => {
  const authorization = request.get('authorization');
  const token = authorization?.startsWith('Bearer ') ? authorization.slice(7) : '';
  const claims = token ? verifyAccessToken(token, secret) : null;
  if (!claims) {
    next(new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.'));
    return;
  }
  try {
    const user = await database.user.findUnique({
      where: { id: claims.sub },
      include: { roles: { include: { role: { include: { permissions: true } } } } },
    });
    if (!user || !user.active || user.deletedAt || user.workshopId !== claims.workshopId) {
      next(new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.'));
      return;
    }
    const permissions = [...new Set(user.roles.flatMap(({ role }) => role.permissions.map(({ permissionCode }) => permissionCode)))];
    const context: AuthContext = {
      userId: user.id,
      workshopId: user.workshopId,
      name: user.name,
      email: user.email,
      mustChangePassword: user.mustChangePassword,
      permissions: permissions as Permission[],
    };
    request.auth = context;
    next();
  } catch (error) {
    next(error);
  }
};

export const requirePermission = (permission: Permission): RequestHandler => (request, _response, next) => {
  if (!request.auth?.permissions.includes(permission)) {
    next(new HttpError(403, 'FORBIDDEN', 'No tenés permiso para realizar esta acción.'));
    return;
  }
  next();
};

export const requireTrustedOrigin = (allowedOrigin: string, allowLoopbackDevProxy = false): RequestHandler => (request, _response, next) => {
  const origin = request.get('origin');
  const remoteAddress = request.socket.remoteAddress;
  const proxyOrigin = request.get('x-taller-proxy-origin');
  const loopbackProxy = allowLoopbackDevProxy
    && ['127.0.0.1', '::1', '::ffff:127.0.0.1'].includes(remoteAddress ?? '')
    && typeof origin === 'string'
    && typeof proxyOrigin === 'string'
    && proxyOrigin === origin;
  if (origin !== allowedOrigin && !loopbackProxy) {
    next(new HttpError(403, 'ORIGIN_NOT_ALLOWED', 'El origen de la solicitud no está permitido.'));
    return;
  }
  next();
};

export const requireCsrf: RequestHandler = (request, _response, next) => {
  const cookie = request.cookies?.csrfToken;
  const header = request.get('x-csrf-token');
  if (typeof cookie !== 'string' || typeof header !== 'string') {
    next(new HttpError(403, 'CSRF_INVALID', 'No se pudo validar la solicitud.'));
    return;
  }
  const left = Buffer.from(cookie);
  const right = Buffer.from(header);
  if (left.length !== right.length || !timingSafeEqual(left, right)) {
    next(new HttpError(403, 'CSRF_INVALID', 'No se pudo validar la solicitud.'));
    return;
  }
  next();
};
