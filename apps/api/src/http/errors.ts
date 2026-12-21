import type { ErrorRequestHandler } from 'express';
import { ZodError } from 'zod';

export class HttpError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    readonly details?: unknown,
  ) {
    super(message);
  }
}

export const errorHandler: ErrorRequestHandler = (error: unknown, request, response, next) => {
  void next;
  const requestId = String(request.id ?? 'unknown');
  if (error instanceof ZodError) {
    response.status(400).json({ code: 'VALIDATION_ERROR', message: 'La solicitud no es válida.', details: error.issues, requestId });
    return;
  }
  if (error instanceof HttpError) {
    response.status(error.status).json({ code: error.code, message: error.message, details: error.details ?? null, requestId });
    return;
  }
  response.status(500).json({ code: 'INTERNAL_ERROR', message: 'Ocurrió un error inesperado.', details: null, requestId });
};
