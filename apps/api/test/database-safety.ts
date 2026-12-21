const databaseName = (url: URL): string => decodeURIComponent(url.pathname.replace(/^\/+/, '')).toLowerCase();

/**
 * Test runners must use a dedicated administrative connection to PostgreSQL's
 * built-in `postgres` database. They create uniquely named temporary databases
 * and never use DATABASE_URL (the app/development/migration connection).
 */
export const getTestAdminUrl = (): URL => {
  if (process.env.DATABASE_URL?.trim()) {
    throw new Error('Refusing to run PostgreSQL tests while DATABASE_URL is set. Unset it and provide TEST_DATABASE_URL pointing to the postgres administrative database.');
  }
  const value = process.env.TEST_DATABASE_URL;
  if (!value) throw new Error('TEST_DATABASE_URL is required for PostgreSQL tests; DATABASE_URL is not used by test runners.');
  const url = new URL(value);
  if (!['postgres:', 'postgresql:'].includes(url.protocol)) throw new Error('TEST_DATABASE_URL must use PostgreSQL.');
  if (databaseName(url) !== 'postgres') throw new Error('TEST_DATABASE_URL must point to the postgres administrative database, never the development/application database.');
  return url;
};
