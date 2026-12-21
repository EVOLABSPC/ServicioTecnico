import { Router } from 'express';
import { Prisma, type PrismaClient } from '@prisma/client';
import { createMetric, WorkshopSettingsSchema } from '@taller-pro/shared';
import type { Environment } from '../../infrastructure/config/env.js';
import { HttpError } from '../errors.js';
import { requireAuth, requirePermission } from '../middleware/auth.js';
import { startOfLocalDay } from '../../application/timezone.js';

export const createWorkspaceRouter = (environment: Environment, database: PrismaClient): Router => {
  const router = Router();
  const authenticate = requireAuth(database, environment.ACCESS_TOKEN_SECRET);

  router.get('/dashboard', authenticate, requirePermission('dashboard:read'), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const workshop = await database.workshop.findUnique({ where: { id: auth.workshopId }, select: { timeZone: true } });
      if (!workshop) throw new HttpError(404, 'WORKSHOP_NOT_FOUND', 'No se encontró el taller.');
      const now = new Date();
      const start = startOfLocalDay(now, workshop.timeZone);
      const [openOrders, todayOrders, overdueOrders, statuses, recentOrders] = await Promise.all([
        database.workOrder.count({ where: { workshopId: auth.workshopId, deletedAt: null, closedAt: null } }),
        database.workOrder.count({ where: { workshopId: auth.workshopId, deletedAt: null, receivedAt: { gte: start } } }),
        database.workOrder.count({ where: { workshopId: auth.workshopId, deletedAt: null, closedAt: null, estimatedDeliveryAt: { lt: now } } }),
        database.orderStatus.findMany({ where: { workshopId: auth.workshopId, isActive: true }, orderBy: { sortOrder: 'asc' }, include: { _count: { select: { workOrders: { where: { deletedAt: null, closedAt: null } } } } } }),
        database.workOrder.findMany({ where: { workshopId: auth.workshopId, deletedAt: null }, orderBy: { receivedAt: 'desc' }, take: 6, include: { currentStatus: true, customer: true, device: true } }),
      ]);
      const period = { from: start.toISOString(), to: now.toISOString() };
      response.json({
        generatedAt: now.toISOString(),
        metrics: {
          openOrders: createMetric({ value: openOrders, quality: 'REAL', sampleSize: openOrders, period, assumptions: [], source: 'work_orders: closedAt IS NULL AND deletedAt IS NULL' }),
          todayOrders: createMetric({ value: todayOrders, quality: 'REAL', sampleSize: todayOrders, period, assumptions: [`Día calendario según la zona horaria del taller (${workshop.timeZone}).`], source: 'work_orders: receivedAt >= inicio del día' }),
          overdueOrders: createMetric({ value: overdueOrders, quality: 'REAL', sampleSize: overdueOrders, period, assumptions: ['Solo órdenes abiertas con fecha estimada vencida.'], source: 'work_orders: estimatedDeliveryAt < ahora' }),
        },
        statusBreakdown: statuses.map((status) => ({ code: status.code, name: status.name, count: status._count.workOrders })),
        recentOrders: recentOrders.map((order) => ({ id: order.id, code: order.code, status: order.currentStatus.name, customer: `${order.customer.firstName} ${order.customer.lastName}`, device: order.device.model, receivedAt: order.receivedAt.toISOString() })),
      });
    } catch (error) { next(error); }
  });

  router.get('/search', authenticate, async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const query = typeof request.query.q === 'string' ? request.query.q.trim().slice(0, 100) : '';
      if (query.length < 2) { response.json({ query, results: [] }); return; }
      const results: Array<{ type: string; id: string; title: string; detail: string; href: string }> = [];
      const tasks: Promise<void>[] = [];
      if (auth.permissions.includes('customers:read')) tasks.push(database.customer.findMany({ where: { workshopId: auth.workshopId, deletedAt: null, OR: [{ firstName: { contains: query, mode: 'insensitive' } }, { lastName: { contains: query, mode: 'insensitive' } }, { phone: { contains: query } }, { email: { contains: query, mode: 'insensitive' } }] }, take: 5, orderBy: { lastName: 'asc' }}).then((rows) => { results.push(...rows.map((row) => ({ type: 'Cliente', id: row.id, title: `${row.firstName} ${row.lastName}`, detail: row.phone ?? row.email ?? 'Sin contacto informado', href: `/clientes/${row.id}` }))); }));
      if (auth.permissions.includes('devices:read')) tasks.push(database.device.findMany({ where: { workshopId: auth.workshopId, deletedAt: null, OR: [{ model: { contains: query, mode: 'insensitive' } }, { serialNumber: { contains: query, mode: 'insensitive' } }] }, take: 5, include: { customer: true, category: true }}).then((rows) => { results.push(...rows.map((row) => ({ type: 'Equipo', id: row.id, title: row.model, detail: `${row.category.name} · ${row.customer.firstName} ${row.customer.lastName}`, href: `/equipos/${row.id}` }))); }));
      if (auth.permissions.includes('orders:read')) tasks.push(database.workOrder.findMany({ where: { workshopId: auth.workshopId, deletedAt: null, OR: [{ code: { contains: query, mode: 'insensitive' } }, { customer: { OR: [{ firstName: { contains: query, mode: 'insensitive' } }, { lastName: { contains: query, mode: 'insensitive' } }] } }, { device: { model: { contains: query, mode: 'insensitive' } } }] }, take: 5, include: { customer: true, device: true, currentStatus: true }}).then((rows) => { results.push(...rows.map((row) => ({ type: 'Orden', id: row.id, title: row.code, detail: `${row.customer.firstName} ${row.customer.lastName} · ${row.device.model} · ${row.currentStatus.name}`, href: `/ordenes/${row.id}` }))); }));
      await Promise.all(tasks);
      response.json({ query, results: results.slice(0, 15) });
    } catch (error) { next(error); }
  });

  router.get('/activity', authenticate, requirePermission('audit:read'), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const limit = Math.min(100, Math.max(1, Number(request.query.limit) || 30));
      const events = await database.auditLog.findMany({ where: { workshopId: auth.workshopId }, orderBy: { occurredAt: 'desc' }, take: limit, include: { actor: { select: { id: true, name: true } } } });
      response.json({ events: events.map((event) => ({ id: event.id, action: event.action, entity: event.entity, entityId: event.entityId, actor: event.actor?.name ?? 'Sistema', occurredAt: event.occurredAt.toISOString() })) });
    } catch (error) { next(error); }
  });

  router.get('/settings', authenticate, requirePermission('settings:read'), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const workshop = await database.workshop.findUnique({ where: { id: auth.workshopId } });
      if (!workshop) throw new HttpError(404, 'WORKSHOP_NOT_FOUND', 'No se encontró el taller.');
      response.json({ settings: { name: workshop.name, currency: workshop.currency, timeZone: workshop.timeZone, taxConfiguration: workshop.taxConfiguration, logoUrl: workshop.logoUrl } });
    } catch (error) { next(error); }
  });

  router.patch('/settings', authenticate, requirePermission('settings:update'), async (request, response, next) => {
    try {
      const auth = request.auth;
      if (!auth) throw new HttpError(401, 'UNAUTHENTICATED', 'Iniciá sesión para continuar.');
      const input = WorkshopSettingsSchema.parse(request.body);
      const settingsData = { ...input, taxConfiguration: input.taxConfiguration as Prisma.InputJsonObject };
      const updated = await database.$transaction(async (transaction) => {
        const before = await transaction.workshop.findUniqueOrThrow({ where: { id: auth.workshopId } });
        const workshop = await transaction.workshop.update({ where: { id: auth.workshopId }, data: settingsData });
        await transaction.auditLog.create({ data: { workshopId: auth.workshopId, actorId: auth.userId, action: 'WORKSHOP_SETTINGS_UPDATED', entity: 'Workshop', entityId: workshop.id, before: { name: before.name, currency: before.currency, timeZone: before.timeZone, taxConfiguration: before.taxConfiguration, logoUrl: before.logoUrl }, after: settingsData, ipAddress: request.ip ?? null, requestId: String(request.id ?? '') } });
        return workshop;
      });
      response.json({ settings: { name: updated.name, currency: updated.currency, timeZone: updated.timeZone, taxConfiguration: updated.taxConfiguration, logoUrl: updated.logoUrl } });
    } catch (error) { next(error); }
  });

  return router;
};
