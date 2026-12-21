import { Prisma } from '@prisma/client';
import { createDatabase } from '../src/infrastructure/database/prisma.js';

const main = async () => {
  const databaseUrl = process.env.DATABASE_URL;
  const command = process.argv[2];
  if (!databaseUrl) throw new Error('DATABASE_URL is required.');
  if (process.env.NODE_ENV === 'production') throw new Error('Demo records are disabled in production.');
  if (process.env.ENABLE_DEMO_DATA !== '1') throw new Error('Set ENABLE_DEMO_DATA=1 to explicitly seed or purge demo records.');
  const hostname = new URL(databaseUrl).hostname;
  if (!['localhost', '127.0.0.1', '::1'].includes(hostname)) throw new Error('Demo commands only accept loopback PostgreSQL hosts.');
  if (command !== 'seed' && command !== 'purge') throw new Error('Usage: pnpm demo:seed | pnpm demo:purge');

  const database = createDatabase(databaseUrl);
  try {
    if (command === 'seed') {
      const created = await database.$transaction(async (transaction) => {
        const workshop = await transaction.workshop.findFirst({ orderBy: { createdAt: 'asc' } });
        if (!workshop) throw new Error('Run the bootstrap seed before loading demo data.');
        const category = await transaction.deviceCategory.findFirst({ where: { workshopId: workshop.id, code: 'CONTROLLERS', isActive: true } });
        const status = await transaction.orderStatus.findFirst({ where: { workshopId: workshop.id, code: 'IN_REPAIR', isActive: true } });
        if (!category || !status) throw new Error('Bootstrap catalogs for the demo data are missing.');
        const customer = await transaction.customer.upsert({
          where: { workshopId_clientOperationId: { workshopId: workshop.id, clientOperationId: 'demo-phase01-customer-001' } },
          update: { firstName: 'Cliente de demostración', lastName: 'E2E', phone: null, email: 'cliente.demo@example.test', notes: 'REGISTRO DE DEMOSTRACIÓN · No contactar.', isDemo: true },
          create: { workshopId: workshop.id, clientOperationId: 'demo-phase01-customer-001', firstName: 'Cliente de demostración', lastName: 'E2E', email: 'cliente.demo@example.test', notes: 'REGISTRO DE DEMOSTRACIÓN · No contactar.', isDemo: true },
        });
        const device = await transaction.device.upsert({
          where: { workshopId_clientOperationId: { workshopId: workshop.id, clientOperationId: 'demo-phase01-device-001' } },
          update: { model: 'Control de demostración', reportedFailures: 'REGISTRO DE DEMOSTRACIÓN · Falla ficticia.', isDemo: true },
          create: { workshopId: workshop.id, clientOperationId: 'demo-phase01-device-001', customerId: customer.id, categoryId: category.id, model: 'Control de demostración', reportedFailures: 'REGISTRO DE DEMOSTRACIÓN · Falla ficticia.', physicalCondition: 'REGISTRO DE DEMOSTRACIÓN', isDemo: true },
        });
        const workOrder = await transaction.workOrder.upsert({
          where: { workshopId_clientOperationId: { workshopId: workshop.id, clientOperationId: 'demo-phase01-order-001' } },
          update: { customerId: customer.id, deviceId: device.id, currentStatusId: status.id, isDemo: true },
          create: { workshopId: workshop.id, clientOperationId: 'demo-phase01-order-001', code: 'DEMO-0001', customerId: customer.id, deviceId: device.id, currentStatusId: status.id, isDemo: true },
        });
        return { customer, device, workOrder };
      }, { isolationLevel: Prisma.TransactionIsolationLevel.Serializable });
      console.info(`Demo data is marked isDemo=true: ${created.customer.id}, ${created.device.id}, ${created.workOrder.id}. No login user or production-style record was created.`);
    } else {
      const removed = await database.$transaction(async (transaction) => {
        const demoOrders = await transaction.workOrder.findMany({ where: { isDemo: true }, select: { id: true } });
        const orderIds = demoOrders.map(({ id }) => id);
        const orders = await transaction.workOrder.deleteMany({ where: { id: { in: orderIds }, isDemo: true, statusHistory: { none: {} } } });
        const devices = await transaction.device.deleteMany({ where: { isDemo: true, workOrders: { none: {} } } });
        const customers = await transaction.customer.deleteMany({ where: { isDemo: true, devices: { none: {} }, workOrders: { none: {} } } });
        const retainedDemoDevices = await transaction.device.count({ where: { isDemo: true } });
        const retainedDemoCustomers = await transaction.customer.count({ where: { isDemo: true } });
        const retainedDemoOrders = await transaction.workOrder.count({ where: { isDemo: true } });
        return { orders: orders.count, devices: devices.count, customers: customers.count, retainedDemoOrders, retainedDemoDevices, retainedDemoCustomers };
      }, { isolationLevel: Prisma.TransactionIsolationLevel.Serializable });
      console.info(`Purged only explicitly marked demo data: ${removed.orders} orders, ${removed.devices} devices, ${removed.customers} customers.`);
      if (removed.retainedDemoOrders || removed.retainedDemoDevices || removed.retainedDemoCustomers) console.warn(`Left referenced demo records intact: ${removed.retainedDemoOrders} order(s), ${removed.retainedDemoDevices} device(s), ${removed.retainedDemoCustomers} customer(s). Remove or resolve their references first; non-demo records were not changed.`);
    }
  } finally {
    await database.$disconnect();
  }
};

void main().catch((error: unknown) => {
  console.error(error instanceof Error ? error.message : 'Demo data operation failed.');
  process.exitCode = 1;
});
