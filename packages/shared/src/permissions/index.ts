export const PERMISSIONS = [
  'dashboard:read',
  'customers:read', 'customers:create', 'customers:update', 'customers:delete',
  'devices:read', 'devices:create', 'devices:update', 'devices:delete',
  'orders:read', 'orders:create', 'orders:update_status', 'orders:assign',
  'catalogs:read', 'catalogs:manage',
  'users:read', 'users:manage',
  'workshop:read', 'workshop:update',
  'settings:read', 'settings:update',
  'audit:read',
  'inventory:read', 'inventory:manage',
  'finance:read', 'finance:manage',
  'reports:read', 'marketing:manage', 'ai:use',
] as const;

export type Permission = (typeof PERMISSIONS)[number];
export const isPermission = (value: string): value is Permission =>
  (PERMISSIONS as readonly string[]).includes(value);

export const hasPermission = (granted: ReadonlySet<string>, required: Permission): boolean =>
  granted.has(required);
