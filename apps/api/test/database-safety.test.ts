import { afterEach, describe, expect, it, vi } from 'vitest';
import { getTestAdminUrl } from './database-safety.js';

afterEach(() => vi.unstubAllEnvs());

describe('PostgreSQL test database guard', () => {
  it('requires an isolated administrative test URL and refuses any DATABASE_URL', () => {
    vi.stubEnv('DATABASE_URL', 'postgresql://localhost:5432/taller_pro');
    vi.stubEnv('TEST_DATABASE_URL', 'postgresql://localhost:5432/postgres');
    expect(() => getTestAdminUrl()).toThrow(/Refusing to run.*DATABASE_URL/);
  });

  it('requires TEST_DATABASE_URL to point to the postgres admin database', () => {
    vi.stubEnv('DATABASE_URL', '');
    vi.stubEnv('TEST_DATABASE_URL', 'postgresql://localhost:5432/taller_pro');
    expect(() => getTestAdminUrl()).toThrow(/postgres administrative database/);
  });

  it('accepts a PostgreSQL admin URL only when DATABASE_URL is unset', () => {
    vi.stubEnv('DATABASE_URL', '');
    vi.stubEnv('TEST_DATABASE_URL', 'postgresql://localhost:5432/postgres');
    expect(getTestAdminUrl().pathname).toBe('/postgres');
  });
});
