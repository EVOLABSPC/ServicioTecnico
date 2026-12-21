import 'dotenv/config';
import { PrismaClient, OrderStatusKind } from '@prisma/client';
import { PrismaPg } from '@prisma/adapter-pg';
import { PERMISSIONS } from '@taller-pro/shared';

const connectionString = process.env.DATABASE_URL;
if (!connectionString) throw new Error('DATABASE_URL is required to seed bootstrap records.');
const prisma = new PrismaClient({ adapter: new PrismaPg({ connectionString }) });
const roles = [
  { code: 'OWNER', name: 'Propietario', grants: PERMISSIONS },
  { code: 'ADMIN', name: 'Administrador', grants: PERMISSIONS.filter((p) => p !== 'ai:use') },
  { code: 'TECHNICIAN', name: 'Técnico', grants: ['dashboard:read', 'devices:read', 'orders:read', 'orders:update_status', 'catalogs:read'] },
  { code: 'RECEPTION', name: 'Recepción', grants: ['dashboard:read', 'customers:read', 'customers:create', 'customers:update', 'devices:read', 'devices:create', 'devices:update', 'orders:read', 'orders:create', 'catalogs:read'] },
  { code: 'VIEWER', name: 'Consulta', grants: ['dashboard:read', 'customers:read', 'devices:read', 'orders:read', 'catalogs:read'] },
] as const;
const statuses: { code: string; name: string; kind: OrderStatusKind; sortOrder: number }[] = [
  { code: 'RECEIVED', name: 'Recibido', kind: 'INTAKE', sortOrder: 10 },
  { code: 'IN_DIAGNOSIS', name: 'En diagnóstico', kind: 'DIAGNOSIS', sortOrder: 20 },
  { code: 'WAITING_APPROVAL', name: 'Esperando aprobación', kind: 'WAITING', sortOrder: 30 },
  { code: 'WAITING_PARTS', name: 'Esperando repuestos', kind: 'WAITING', sortOrder: 40 },
  { code: 'WAITING_CUSTOMER', name: 'Esperando respuesta del cliente', kind: 'WAITING', sortOrder: 50 },
  { code: 'IN_REPAIR', name: 'En reparación', kind: 'IN_PROGRESS', sortOrder: 60 },
  { code: 'TESTING', name: 'En pruebas', kind: 'IN_PROGRESS', sortOrder: 70 },
  { code: 'READY', name: 'Listo para entregar', kind: 'READY', sortOrder: 80 },
  { code: 'DELIVERED', name: 'Entregado', kind: 'DELIVERED', sortOrder: 90 },
  { code: 'CLOSED_NO_REPAIR', name: 'Cerrado sin reparación', kind: 'CLOSED_UNSUCCESSFUL', sortOrder: 100 },
  { code: 'CANCELLED', name: 'Cancelado', kind: 'CANCELLED', sortOrder: 110 },
  { code: 'CLOSED_OTHER', name: 'Cerrado', kind: 'CLOSED_UNSUCCESSFUL', sortOrder: 120 },
];

async function main() {
  const workshop = await prisma.workshop.upsert({
    where: { id: 'bootstrap-workshop' },
    update: {},
    create: { id: 'bootstrap-workshop', name: 'Taller sin configurar' },
  });
  for (const permission of PERMISSIONS) {
    await prisma.permission.upsert({ where: { code: permission }, update: {}, create: { code: permission, description: permission } });
  }
  for (const roleData of roles) {
    const role = await prisma.role.upsert({ where: { code: roleData.code }, update: { name: roleData.name }, create: { code: roleData.code, name: roleData.name } });
    for (const permissionCode of roleData.grants) {
      await prisma.rolePermission.upsert({ where: { roleId_permissionCode: { roleId: role.id, permissionCode } }, update: {}, create: { roleId: role.id, permissionCode } });
    }
  }
  for (const status of statuses) {
    await prisma.orderStatus.upsert({
      where: { workshopId_code: { workshopId: workshop.id, code: status.code } },
      update: { name: status.name, kind: status.kind, sortOrder: status.sortOrder },
      create: { ...status, workshopId: workshop.id, isDefault: true },
    });
  }
  const categories: { code: string; name: string; parentCode?: string }[] = [
    { code: 'CONSOLES', name: 'Consolas' },
    { code: 'PLAYSTATION', name: 'PlayStation', parentCode: 'CONSOLES' },
    { code: 'XBOX', name: 'Xbox', parentCode: 'CONSOLES' },
    { code: 'NINTENDO', name: 'Nintendo', parentCode: 'CONSOLES' },
    { code: 'CONTROLLERS', name: 'Joysticks y controles' },
  ];
  const categoryIds = new Map<string, string>();
  for (const category of categories) {
    const row = await prisma.deviceCategory.upsert({
      where: { workshopId_code: { workshopId: workshop.id, code: category.code } },
      update: { name: category.name },
      create: { workshopId: workshop.id, code: category.code, name: category.name, parentId: category.parentCode ? (categoryIds.get(category.parentCode) ?? null) : null },
    });
    categoryIds.set(category.code, row.id);
  }
}

main().finally(async () => prisma.$disconnect());
