import { createHmac } from 'node:crypto';
import type { RequestHandler } from 'express';
import { Prisma, type PrismaClient } from '@prisma/client';
import { HttpError } from '../errors.js';

const KEY_PATTERN = /^[A-Za-z0-9._:-]{8,128}$/;

/** Persistent JSON-response idempotency guard for mutation routes. */
export const idempotencyKey = (database: PrismaClient, secret: string): RequestHandler => async (request, response, next) => {
  const key = request.get('Idempotency-Key');
  if (!key || !KEY_PATTERN.test(key)) {
    next(new HttpError(400, 'IDEMPOTENCY_KEY_REQUIRED', 'Se requiere una clave Idempotency-Key válida.'));
    return;
  }
  const principal = request.auth?.userId ?? request.ip ?? 'anonymous';
  const scope = `${principal}:${request.method}:${request.baseUrl}${request.path}`;
  const requestHash = createHmac('sha256', secret).update(JSON.stringify(request.body ?? null)).digest('hex');
  try {
    let record;
    try {
      record = await database.idempotencyKey.create({
        data: { key, scope, requestHash, expiresAt: new Date(Date.now() + 24 * 60 * 60 * 1000) },
      });
    } catch (error) {
      if (!(error instanceof Prisma.PrismaClientKnownRequestError) || error.code !== 'P2002') throw error;
      record = await database.idempotencyKey.findUnique({ where: { scope_key: { scope, key } } });
      if (!record) throw error;
      if (record.requestHash !== requestHash) {
        throw new HttpError(409, 'IDEMPOTENCY_KEY_REUSED', 'La clave ya fue utilizada con otro contenido.');
      }
      if (record.response !== null && record.statusCode !== null) {
        response.status(record.statusCode).json(record.response);
        return;
      }
      throw new HttpError(409, 'IDEMPOTENCY_REQUEST_IN_PROGRESS', 'La operación con esta clave está en curso.');
    }

    const sendJson = response.json.bind(response);
    response.json = ((body?: unknown) => {
      const statusCode = response.statusCode;
      void database.idempotencyKey.update({
        where: { id: record.id },
        data: { response: body === undefined ? Prisma.JsonNull : (body as Prisma.InputJsonValue), statusCode },
      }).then(() => sendJson(body)).catch(next);
      return response;
    }) as typeof response.json;
    next();
  } catch (error) {
    next(error);
  }
};
