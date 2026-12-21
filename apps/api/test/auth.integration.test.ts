import { createHash } from 'node:crypto';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { createRealPostgresTestContext, type RealPostgresTestContext } from './real-postgres.js';

const origin = 'http://localhost:5173';
const ownerEmail = 'owner.integration@example.test';
const ownerPassword = 'Owner-Password-123!';
let context: RealPostgresTestContext;
let ownerId = '';

const cookiePair = (response: request.Response, name: string): string => {
  const header = response.headers['set-cookie'];
  const cookies = Array.isArray(header) ? header : [];
  const match = cookies.find((cookie: string) => cookie.startsWith(`${name}=`));
  if (!match) throw new Error(`Missing ${name} cookie.`);
  return match.split(';', 1)[0] ?? '';
};
const cookieValue = (pair: string): string => pair.slice(pair.indexOf('=') + 1);

beforeAll(async () => { context = await createRealPostgresTestContext(); }, 30_000);
afterAll(async () => { await context?.cleanup(); }, 30_000);

describe.sequential('auth and RBAC (PostgreSQL)', () => {
  it('checks trusted origins and CSRF, creates only the first owner and audits setup', async () => {
    const badOrigin = await request(context.app).post('/api/v1/auth/setup').set('Origin', 'https://untrusted.example').send({ name: 'Invitado', email: ownerEmail, password: ownerPassword });
    expect(badOrigin.status).toBe(403);
    expect(badOrigin.body.code).toBe('ORIGIN_NOT_ALLOWED');
    const previewProxy = await request(context.app).post('/api/v1/auth/login').set('Origin', 'https://preview.example.test').set('X-Taller-Proxy-Origin', 'https://preview.example.test').send({ email: ownerEmail, password: ownerPassword });
    expect(previewProxy.status).toBe(401);
    expect(previewProxy.body.code).toBe('INVALID_CREDENTIALS');
    const missingOrigin = await request(context.app).post('/api/v1/auth/login').send({ email: ownerEmail, password: ownerPassword });
    expect(missingOrigin.status).toBe(403);
    const missingCsrf = await request(context.app).post('/api/v1/auth/refresh').set('Origin', origin);
    expect(missingCsrf.status).toBe(403);
    expect(missingCsrf.body.code).toBe('CSRF_INVALID');

    const first = await request(context.app).post('/api/v1/auth/setup').set('Origin', origin).send({ name: 'Dueña inicial', email: ownerEmail, password: ownerPassword });
    expect(first.status).toBe(201);
    expect(first.body.user.email).toBe(ownerEmail);
    expect(first.body.accessToken).toEqual(expect.any(String));
    ownerId = first.body.user.id as string;
    expect(first.headers['set-cookie']).toEqual(expect.arrayContaining([expect.stringContaining('refreshToken='), expect.stringContaining('csrfToken=')]));
    expect(await context.database.user.count()).toBe(1);
    expect(await context.database.auditLog.count({ where: { action: 'OWNER_SETUP', entityId: ownerId } })).toBe(1);

    const second = await request(context.app).post('/api/v1/auth/setup').set('Origin', origin).send({ name: 'Otro', email: 'other@example.test', password: ownerPassword });
    expect(second.status).toBe(409);
    expect(second.body.code).toBe('SETUP_ALREADY_COMPLETED');
    expect(await context.database.user.count()).toBe(1);
  });

  it('uses indistinguishable credential errors, allows login and enforces account rate limits', async () => {
    const invalidPassword = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: ownerEmail, password: 'wrong-password-123' });
    const unknownAccount = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: 'missing@example.test', password: 'wrong-password-123' });
    expect(invalidPassword.status).toBe(401);
    expect(unknownAccount.status).toBe(401);
    expect(unknownAccount.body).toMatchObject({ code: invalidPassword.body.code, message: invalidPassword.body.message, details: invalidPassword.body.details });

    const valid = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: ownerEmail, password: ownerPassword });
    expect(valid.status).toBe(200);
    expect(valid.body.accessToken).toEqual(expect.any(String));
    expect(valid.headers['set-cookie']).toEqual(expect.arrayContaining([expect.stringContaining('HttpOnly'), expect.stringContaining('refreshToken=')]));

    let lastStatus = 0;
    for (let attempt = 0; attempt < 9; attempt += 1) {
      const result = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: 'limit@example.test', password: 'not-correct-123' });
      lastStatus = result.status;
    }
    expect(lastStatus).toBe(429);
  }, 30_000);

  it('rotates refresh tokens and revokes the family when a rotated token is reused', async () => {
    const login = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: ownerEmail, password: ownerPassword });
    const oldRefreshCookie = cookiePair(login, 'refreshToken');
    const oldCsrfCookie = cookiePair(login, 'csrfToken');
    const refresh = await request(context.app)
      .post('/api/v1/auth/refresh')
      .set('Origin', origin)
      .set('Cookie', [oldRefreshCookie, oldCsrfCookie])
      .set('X-CSRF-Token', cookieValue(oldCsrfCookie));
    expect(refresh.status).toBe(200);
    expect(refresh.body.accessToken).toEqual(expect.any(String));
    const newRefreshCookie = cookiePair(refresh, 'refreshToken');
    const newCsrfCookie = cookiePair(refresh, 'csrfToken');
    expect(cookieValue(newRefreshCookie)).not.toBe(cookieValue(oldRefreshCookie));

    const reused = await request(context.app)
      .post('/api/v1/auth/refresh')
      .set('Origin', origin)
      .set('Cookie', [oldRefreshCookie, oldCsrfCookie])
      .set('X-CSRF-Token', cookieValue(oldCsrfCookie));
    expect(reused.status).toBe(401);
    const oldHash = createHash('sha256').update(cookieValue(oldRefreshCookie)).digest('hex');
    const oldToken = await context.database.refreshToken.findUniqueOrThrow({ where: { tokenHash: oldHash } });
    const family = await context.database.refreshToken.findMany({ where: { familyId: oldToken.familyId } });
    expect(family.length).toBe(2);
    expect(family.every((token) => token.revokedAt !== null)).toBe(true);
    expect(family.some((token) => token.reuseDetectedAt !== null)).toBe(true);
    expect(newCsrfCookie).not.toBe(oldCsrfCookie);
  });

  it('serves scoped dashboard metrics, searchable records, activity and auditable workshop settings', async () => {
    const ownerLogin = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: ownerEmail, password: ownerPassword });
    const ownerAccess = ownerLogin.body.accessToken as string;
    const dashboard = await request(context.app).get('/api/v1/dashboard').set('Authorization', `Bearer ${ownerAccess}`);
    expect(dashboard.status).toBe(200);
    expect(dashboard.body.metrics.openOrders).toMatchObject({ value: 0, quality: 'REAL', source: expect.stringContaining('work_orders') });

    const before = await request(context.app).get('/api/v1/settings').set('Authorization', `Bearer ${ownerAccess}`);
    expect(before.body.settings.name).toBe('Taller de integración');
    const updated = await request(context.app).patch('/api/v1/settings').set('Authorization', `Bearer ${ownerAccess}`).send({ ...before.body.settings, name: 'Taller actualizado' });
    expect(updated.status).toBe(200);
    expect(updated.body.settings.name).toBe('Taller actualizado');

    const otherWorkshop = await context.database.workshop.create({ data: { name: 'Otro taller' } });
    await context.database.customer.create({ data: { workshopId: otherWorkshop.id, firstName: 'Cliente', lastName: 'Aislado' } });
    const isolatedSearch = await request(context.app).get('/api/v1/search?q=Aislado').set('Authorization', `Bearer ${ownerAccess}`);
    expect(isolatedSearch.body.results).toHaveLength(0);

    const category = await context.database.deviceCategory.create({ data: { workshopId: context.workshopId, code: 'CONTROLS', name: 'Controles' } });
    const status = await context.database.orderStatus.create({ data: { workshopId: context.workshopId, code: 'IN_PROGRESS', name: 'En reparación', kind: 'IN_PROGRESS', sortOrder: 10 } });
    const customer = await context.database.customer.create({ data: { workshopId: context.workshopId, firstName: 'Sofía', lastName: 'Pérez', phone: '+5493434000000' } });
    const device = await context.database.device.create({ data: { workshopId: context.workshopId, customerId: customer.id, categoryId: category.id, model: 'Control DualSense', reportedFailures: 'No enciende' } });
    await context.database.workOrder.create({ data: { workshopId: context.workshopId, code: 'TP-0042', customerId: customer.id, deviceId: device.id, currentStatusId: status.id } });
    const search = await request(context.app).get('/api/v1/search?q=Sofía').set('Authorization', `Bearer ${ownerAccess}`);
    expect(search.status).toBe(200);
    expect(search.body.results.map((result: { type: string }) => result.type)).toEqual(expect.arrayContaining(['Cliente', 'Orden']));
    const orderSearch = await request(context.app).get('/api/v1/search?q=TP-0042').set('Authorization', `Bearer ${ownerAccess}`);
    expect(orderSearch.body.results[0].title).toBe('TP-0042');
    const activity = await request(context.app).get('/api/v1/activity').set('Authorization', `Bearer ${ownerAccess}`);
    expect(activity.body.events.some((event: { action: string }) => event.action === 'WORKSHOP_SETTINGS_UPDATED')).toBe(true);
  });

  it('enforces permission checks, idempotent user creation, last-owner protection and immediate deactivation', async () => {
    const ownerLogin = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: ownerEmail, password: ownerPassword });
    const ownerAccess = ownerLogin.body.accessToken as string;
    const userInput = { name: 'Técnico Uno', email: 'technician.integration@example.test', password: 'Technician-Password-123!', roleCodes: ['TECHNICIAN'] };
    const created = await request(context.app).post('/api/v1/users').set('Authorization', `Bearer ${ownerAccess}`).set('Idempotency-Key', 'integration-user-create-0001').send(userInput);
    expect(created.status).toBe(201);
    const createdAgain = await request(context.app).post('/api/v1/users').set('Authorization', `Bearer ${ownerAccess}`).set('Idempotency-Key', 'integration-user-create-0001').send(userInput);
    expect(createdAgain.status).toBe(201);
    expect(createdAgain.body).toEqual(created.body);
    const technicianId = created.body.user.id as string;
    expect(await context.database.user.count({ where: { email: userInput.email } })).toBe(1);

    const technicianLogin = await request(context.app).post('/api/v1/auth/login').set('Origin', origin).send({ email: userInput.email, password: userInput.password });
    expect(technicianLogin.status).toBe(200);
    const technicianAccess = technicianLogin.body.accessToken as string;
    const denied = await request(context.app).get('/api/v1/users').set('Authorization', `Bearer ${technicianAccess}`);
    expect(denied.status).toBe(403);

    const demotion = await request(context.app).patch(`/api/v1/users/${ownerId}`).set('Authorization', `Bearer ${ownerAccess}`).send({ roleCodes: ['ADMIN'] });
    expect(demotion.status).toBe(409);
    expect(demotion.body.code).toBe('LAST_OWNER_REQUIRED');
    const deactivated = await request(context.app).patch(`/api/v1/users/${technicianId}`).set('Authorization', `Bearer ${ownerAccess}`).send({ active: false });
    expect(deactivated.status).toBe(200);
    const nowDenied = await request(context.app).get('/api/v1/auth/me').set('Authorization', `Bearer ${technicianAccess}`);
    expect(nowDenied.status).toBe(401);
    expect(await context.database.auditLog.count({ where: { action: 'USER_CREATED', entityId: technicianId } })).toBe(1);
    expect(await context.database.auditLog.count({ where: { action: 'USER_UPDATED', entityId: technicianId } })).toBe(1);
  });
});
