import { describe, expect, it } from 'vitest';
import { loadEnvironment } from '../src/infrastructure/config/env.js';

const validEnvironment = {
  DATABASE_URL: 'postgresql://taller:secret@localhost:5432/taller_pro',
  WEB_ORIGIN: 'http://localhost:5173',
  ACCESS_TOKEN_SECRET: 'a-secure-local-test-secret-with-at-least-32-chars',
};

describe('environment validation', () => {
  it('applies safe development defaults', () => {
    expect(loadEnvironment(validEnvironment)).toMatchObject({ NODE_ENV: 'development', API_PORT: 4000 });
  });
  it('fails clearly when required settings are missing', () => {
    expect(() => loadEnvironment({})).toThrow(/Invalid environment configuration/);
  });
});
