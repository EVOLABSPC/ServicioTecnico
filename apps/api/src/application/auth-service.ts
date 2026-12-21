import { createHash, createHmac, randomBytes, randomUUID, timingSafeEqual } from 'node:crypto';
import bcrypt from 'bcryptjs';
import { Prisma, type PrismaClient, type User } from '@prisma/client';
import type { Environment } from '../infrastructure/config/env.js';
import { HttpError } from '../http/errors.js';

const bcryptCost = 12;

export type AccessClaims = { sub: string; workshopId: string; iat: number; exp: number };
export type RequestMeta = { ipAddress?: string | undefined; requestId?: string | undefined; userAgent?: string | undefined };

const sha256 = (value: string): string => createHash('sha256').update(value).digest('hex');

export const hashPassword = (password: string): Promise<string> => bcrypt.hash(password, bcryptCost);
export const verifyPassword = (password: string, passwordHash: string): Promise<boolean> => bcrypt.compare(password, passwordHash);

export const createAccessToken = (user: Pick<User, 'id' | 'workshopId'>, environment: Environment): string => {
  const now = Math.floor(Date.now() / 1000);
  const claims: AccessClaims = {
    sub: user.id,
    workshopId: user.workshopId,
    iat: now,
    exp: now + environment.ACCESS_TOKEN_TTL_SECONDS,
  };
  const header = Buffer.from(JSON.stringify({ alg: 'HS256', typ: 'JWT' })).toString('base64url');
  const payload = Buffer.from(JSON.stringify(claims)).toString('base64url');
  const input = `${header}.${payload}`;
  const signature = createHmac('sha256', environment.ACCESS_TOKEN_SECRET).update(input).digest('base64url');
  return `${input}.${signature}`;
};

export const verifyAccessToken = (token: string, secret: string): AccessClaims | null => {
  const parts = token.split('.');
  if (parts.length !== 3) return null;
  const [header, payload, signature] = parts;
  if (!header || !payload || !signature) return null;
  const expected = createHmac('sha256', secret).update(`${header}.${payload}`).digest();
  let received: Buffer;
  try {
    received = Buffer.from(signature, 'base64url');
  } catch {
    return null;
  }
  if (expected.length !== received.length || !timingSafeEqual(expected, received)) return null;
  try {
    const decodedHeader = JSON.parse(Buffer.from(header, 'base64url').toString('utf8')) as { alg?: unknown };
    const claims = JSON.parse(Buffer.from(payload, 'base64url').toString('utf8')) as Partial<AccessClaims>;
    if (decodedHeader.alg !== 'HS256' || typeof claims.sub !== 'string' || typeof claims.workshopId !== 'string') return null;
    if (typeof claims.exp !== 'number' || claims.exp <= Math.floor(Date.now() / 1000)) return null;
    if (typeof claims.iat !== 'number') return null;
    return claims as AccessClaims;
  } catch {
    return null;
  }
};

export const createInitialOwner = async (
  database: PrismaClient,
  input: { name: string; email: string; password: string },
  meta: RequestMeta = {},
): Promise<Pick<User, 'id' | 'name' | 'email' | 'workshopId'>> => {
  const email = input.email.trim().toLowerCase();
  const passwordHash = await hashPassword(input.password);
  try {
    return await database.$transaction(async (transaction) => {
      const workshops = await transaction.$queryRaw<Array<{ id: string }>>`SELECT "id" FROM "workshops" ORDER BY "createdAt" ASC LIMIT 1 FOR UPDATE`;
      const workshop = workshops[0];
      if (!workshop) throw new HttpError(503, 'BOOTSTRAP_REQUIRED', 'Ejecutá primero el seed de configuración inicial.');
      if (await transaction.user.count() > 0) {
        throw new HttpError(409, 'SETUP_ALREADY_COMPLETED', 'La configuración inicial ya fue completada.');
      }
      const ownerRole = await transaction.role.findUnique({ where: { code: 'OWNER' } });
      if (!ownerRole) throw new HttpError(503, 'BOOTSTRAP_REQUIRED', 'No está disponible el rol de propietario.');
      const user = await transaction.user.create({
        data: { workshopId: workshop.id, name: input.name.trim(), email, passwordHash, mustChangePassword: false, roles: { create: { roleId: ownerRole.id } } },
      });
      await transaction.auditLog.create({
        data: {
          workshopId: workshop.id,
          actorId: user.id,
          action: 'OWNER_SETUP',
          entity: 'User',
          entityId: user.id,
          after: { name: user.name, email: user.email, roles: ['OWNER'] },
          ipAddress: meta.ipAddress ?? null,
          requestId: meta.requestId ?? null,
        },
      });
      return { id: user.id, name: user.name, email: user.email, workshopId: user.workshopId };
    }, { isolationLevel: Prisma.TransactionIsolationLevel.Serializable });
  } catch (error) {
    if (error instanceof HttpError) throw error;
    if (error instanceof Prisma.PrismaClientKnownRequestError && error.code === 'P2034') {
      throw new HttpError(409, 'SETUP_ALREADY_COMPLETED', 'La configuración inicial ya fue completada.');
    }
    throw error;
  }
};

export type SessionCredentials = {
  accessToken: string;
  refreshToken: string;
  csrfToken: string;
};

export const issueSession = async (
  database: PrismaClient,
  user: Pick<User, 'id' | 'workshopId'>,
  environment: Environment,
  meta: RequestMeta,
): Promise<SessionCredentials> => {
  const refreshToken = randomBytes(48).toString('base64url');
  const familyId = randomUUID();
  const csrfToken = randomBytes(32).toString('base64url');
  const expiresAt = new Date(Date.now() + environment.REFRESH_TOKEN_TTL_DAYS * 86_400_000);
  await database.refreshToken.create({
    data: {
      userId: user.id,
      tokenHash: sha256(refreshToken),
      familyId,
      expiresAt,
      ipAddress: meta.ipAddress ?? null,
      userAgent: meta.userAgent ?? null,
    },
  });
  return { accessToken: createAccessToken(user, environment), refreshToken, csrfToken };
};

export type RefreshResult =
  | { kind: 'invalid' }
  | { kind: 'reused' }
  | { kind: 'rotated'; credentials: SessionCredentials; user: Pick<User, 'id' | 'name' | 'email' | 'workshopId' | 'mustChangePassword'> };

export const rotateRefreshToken = async (
  database: PrismaClient,
  rawToken: string,
  environment: Environment,
  meta: RequestMeta,
): Promise<RefreshResult> => {
  const oldHash = sha256(rawToken);
  const nextRawToken = randomBytes(48).toString('base64url');
  const nextCsrf = randomBytes(32).toString('base64url');
  const now = new Date();
  const result = await database.$transaction(async (transaction): Promise<RefreshResult> => {
    const rows = await transaction.$queryRaw<Array<{ id: string }>>`SELECT "id" FROM "refresh_tokens" WHERE "tokenHash" = ${oldHash} FOR UPDATE`;
    const rowId = rows[0]?.id;
    if (!rowId) return { kind: 'invalid' };
    const token = await transaction.refreshToken.findUnique({ where: { id: rowId }, include: { user: true } });
    if (!token) return { kind: 'invalid' };
    if (token.revokedAt) {
      await transaction.refreshToken.updateMany({ where: { familyId: token.familyId, revokedAt: null }, data: { revokedAt: now, reuseDetectedAt: now } });
      await transaction.auditLog.create({
        data: { workshopId: token.user.workshopId, actorId: token.userId, action: 'REFRESH_REUSE_DETECTED', entity: 'RefreshToken', entityId: token.id, ipAddress: meta.ipAddress ?? null, requestId: meta.requestId ?? null },
      });
      return { kind: 'reused' };
    }
    if (token.expiresAt <= now || !token.user.active || token.user.deletedAt) {
      await transaction.refreshToken.update({ where: { id: token.id }, data: { revokedAt: now } });
      return { kind: 'invalid' };
    }
    const replacement = await transaction.refreshToken.create({
      data: {
        userId: token.userId,
        tokenHash: sha256(nextRawToken),
        familyId: token.familyId,
        expiresAt: new Date(now.getTime() + environment.REFRESH_TOKEN_TTL_DAYS * 86_400_000),
        ipAddress: meta.ipAddress ?? null,
        userAgent: meta.userAgent ?? null,
      },
    });
    await transaction.refreshToken.update({ where: { id: token.id }, data: { revokedAt: now, replacedByTokenId: replacement.id } });
    return {
      kind: 'rotated',
      credentials: { accessToken: createAccessToken(token.user, environment), refreshToken: nextRawToken, csrfToken: nextCsrf },
      user: { id: token.user.id, name: token.user.name, email: token.user.email, workshopId: token.user.workshopId, mustChangePassword: token.user.mustChangePassword },
    };
  }, { isolationLevel: Prisma.TransactionIsolationLevel.Serializable });
  return result;
};

export const revokeRefreshToken = async (database: PrismaClient, rawToken: string | undefined): Promise<void> => {
  if (!rawToken) return;
  await database.refreshToken.updateMany({ where: { tokenHash: sha256(rawToken), revokedAt: null }, data: { revokedAt: new Date() } });
};

export const hashOpaqueToken = sha256;
