import { Prisma, type PrismaClient } from '@prisma/client';
import type { CreateUserInput, UpdateUserInput } from '@taller-pro/shared';
import type { AuthContext } from '../http/auth-context.js';
import { HttpError } from '../http/errors.js';
import { hashPassword, type RequestMeta } from './auth-service.js';

const safeUser = (user: {
  id: string; name: string; email: string; active: boolean; mustChangePassword: boolean; createdAt: Date;
  roles: Array<{ role: { code: string; name: string } }>;
}) => ({
  id: user.id,
  name: user.name,
  email: user.email,
  active: user.active,
  mustChangePassword: user.mustChangePassword,
  createdAt: user.createdAt,
  roles: user.roles.map(({ role }) => ({ code: role.code, name: role.name })),
});

const auditSafeUser = (user: Parameters<typeof safeUser>[0]) => ({
  ...safeUser(user),
  createdAt: user.createdAt.toISOString(),
});

const getRoleIds = async (transaction: Prisma.TransactionClient, codes: string[]) => {
  const roles = await transaction.role.findMany({ where: { code: { in: codes } } });
  if (roles.length !== new Set(codes).size) throw new HttpError(400, 'INVALID_ROLE', 'Uno o más roles no son válidos.');
  return roles;
};

export const listUsers = async (database: PrismaClient, workshopId: string) => {
  const users = await database.user.findMany({
    where: { workshopId, deletedAt: null },
    include: { roles: { include: { role: true } } },
    orderBy: [{ name: 'asc' }, { email: 'asc' }],
  });
  return users.map(safeUser);
};

export const createManagedUser = async (
  database: PrismaClient,
  actor: AuthContext,
  input: CreateUserInput,
  meta: RequestMeta,
) => {
  const passwordHash = await hashPassword(input.password);
  return database.$transaction(async (transaction) => {
    await transaction.$queryRaw`SELECT "id" FROM "workshops" WHERE "id" = ${actor.workshopId} FOR UPDATE`;
    const roles = await getRoleIds(transaction, input.roleCodes);
    const user = await transaction.user.create({
      data: {
        workshopId: actor.workshopId,
        name: input.name.trim(),
        email: input.email.toLowerCase(),
        passwordHash,
        mustChangePassword: true,
        roles: { create: roles.map((role) => ({ roleId: role.id })) },
      },
      include: { roles: { include: { role: true } } },
    });
    await transaction.auditLog.create({
      data: {
        workshopId: actor.workshopId,
        actorId: actor.userId,
        action: 'USER_CREATED',
        entity: 'User',
        entityId: user.id,
        after: auditSafeUser(user),
        ipAddress: meta.ipAddress ?? null,
        requestId: meta.requestId ?? null,
      },
    });
    return safeUser(user);
  }, { isolationLevel: Prisma.TransactionIsolationLevel.Serializable });
};

export const updateManagedUser = async (
  database: PrismaClient,
  actor: AuthContext,
  userId: string,
  input: UpdateUserInput,
  meta: RequestMeta,
) => {
  const passwordHash = input.password ? await hashPassword(input.password) : undefined;
  return database.$transaction(async (transaction) => {
    await transaction.$queryRaw`SELECT "id" FROM "workshops" WHERE "id" = ${actor.workshopId} FOR UPDATE`;
    const current = await transaction.user.findFirst({
      where: { id: userId, workshopId: actor.workshopId, deletedAt: null },
      include: { roles: { include: { role: true } } },
    });
    if (!current) throw new HttpError(404, 'USER_NOT_FOUND', 'No se encontró el usuario.');
    const nextActive = input.active ?? current.active;
    const nextRoleCodes = input.roleCodes ?? current.roles.map(({ role }) => role.code);
    const isCurrentOwner = current.roles.some(({ role }) => role.code === 'OWNER');
    const willBeOwner = nextRoleCodes.includes('OWNER');
    if (isCurrentOwner && current.active && (!nextActive || !willBeOwner)) {
      const activeOwners = await transaction.user.count({
        where: { workshopId: actor.workshopId, active: true, deletedAt: null, roles: { some: { role: { code: 'OWNER' } } } },
      });
      if (activeOwners <= 1) throw new HttpError(409, 'LAST_OWNER_REQUIRED', 'No se puede desactivar ni degradar al último propietario activo.');
    }
    const roles = input.roleCodes ? await getRoleIds(transaction, input.roleCodes) : undefined;
    const updated = await transaction.user.update({
      where: { id: current.id },
      data: {
        ...(input.active === undefined ? {} : { active: input.active }),
        ...(passwordHash === undefined ? {} : { passwordHash, mustChangePassword: true }),
        ...(roles === undefined ? {} : { roles: { deleteMany: {}, create: roles.map((role) => ({ roleId: role.id })) } }),
      },
      include: { roles: { include: { role: true } } },
    });
    if (!updated.active || passwordHash || (isCurrentOwner && !willBeOwner)) {
      await transaction.refreshToken.updateMany({ where: { userId: updated.id, revokedAt: null }, data: { revokedAt: new Date() } });
    }
    await transaction.auditLog.create({
      data: {
        workshopId: actor.workshopId,
        actorId: actor.userId,
        action: 'USER_UPDATED',
        entity: 'User',
        entityId: updated.id,
        before: { ...auditSafeUser(current), roles: current.roles.map(({ role }) => role.code) },
        after: { ...auditSafeUser(updated), roles: updated.roles.map(({ role }) => role.code) },
        ipAddress: meta.ipAddress ?? null,
        requestId: meta.requestId ?? null,
      },
    });
    return safeUser(updated);
  }, { isolationLevel: Prisma.TransactionIsolationLevel.Serializable });
};
