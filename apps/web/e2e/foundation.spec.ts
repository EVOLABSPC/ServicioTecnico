import { expect, test } from '@playwright/test';

const ownerEmail = 'fase01.owner@example.test';
const ownerPassword = 'Test-Only-Fase-01-2026!';

test('owner setup/login, dashboard, search, user administration and settings work against PostgreSQL API', async ({ page, browser }) => {
  await page.goto('/');
  await expect(page.getByLabel('Correo electrónico')).toBeVisible({ timeout: 10_000 });
  const setupName = page.getByLabel('Nombre y apellido');
  if (await setupName.isVisible().catch(() => false)) {
    await setupName.fill('Propietaria E2E');
    await page.getByLabel('Correo electrónico').fill(ownerEmail);
    await page.locator('input[type="password"]').fill(ownerPassword);
    await page.getByRole('button', { name: 'Crear espacio y continuar' }).click();
  } else {
    await page.getByLabel('Correo electrónico').fill(ownerEmail);
    await page.locator('input[type="password"]').fill(ownerPassword);
    await page.getByRole('button', { name: 'Ingresar' }).click();
  }

  await expect(page.getByRole('heading', { name: 'Buen día' })).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText('Órdenes abiertas', { exact: true })).toBeVisible();
  await expect(page.getByText('Dato real')).toHaveCount(3);
  await expect(page.getByText('Todavía no hay órdenes', { exact: true })).toBeVisible();
  await page.getByRole('textbox', { name: 'Buscar clientes, equipos u órdenes' }).fill('ZZ-ninguna-coincidencia');
  await expect(page.getByText('Sin coincidencias visibles para tu perfil.')).toBeVisible();

  await page.getByRole('button', { name: 'Usuarios' }).click();
  await expect(page.getByRole('heading', { name: 'Usuarios' })).toBeVisible();
  await page.getByRole('button', { name: '+ Agregar usuario' }).click();
  const email = `e2e-${Date.now()}@example.test`;
  await page.getByLabel('Nombre', { exact: true }).fill('Técnico de prueba');
  await page.getByLabel('Correo', { exact: true }).fill(email);
  await page.getByLabel('Contraseña inicial').fill('Test-Only-Temp-2026!');
  await page.getByRole('button', { name: 'Crear usuario' }).click();
  const row = page.getByRole('row').filter({ hasText: email });
  await expect(row).toBeVisible();
  await expect(row.getByText('Debe cambiar contraseña')).toBeVisible();
  const employeePage = await browser.newPage({ baseURL: `http://localhost:${process.env.E2E_WEB_PORT ?? '5173'}` });
  await employeePage.goto('/');
  await expect(employeePage.getByLabel('Correo electrónico')).toBeVisible();
  await employeePage.getByLabel('Correo electrónico').fill(email);
  await employeePage.locator('input[type="password"]').fill('Test-Only-Temp-2026!');
  await employeePage.getByRole('button', { name: 'Ingresar' }).click();
  await expect(employeePage.getByRole('heading', { name: 'Actualizá tu contraseña' })).toBeVisible();
  await employeePage.getByLabel('Contraseña actual').fill('Test-Only-Temp-2026!');
  await employeePage.locator('input[autocomplete="new-password"]').nth(0).fill('Test-Only-Changed-2026!');
  await employeePage.locator('input[autocomplete="new-password"]').nth(1).fill('Test-Only-Changed-2026!');
  await employeePage.getByRole('button', { name: 'Guardar nueva contraseña' }).click();
  await expect(employeePage.getByRole('heading', { name: 'Ingresá a tu taller' })).toBeVisible();
  await employeePage.getByLabel('Correo electrónico').fill(email);
  await employeePage.locator('input[type="password"]').fill('Test-Only-Changed-2026!');
  await employeePage.getByRole('button', { name: 'Ingresar' }).click();
  await expect(employeePage.getByRole('heading', { name: 'Buen día' })).toBeVisible();
  await expect(employeePage.getByRole('button', { name: 'Usuarios' })).toHaveCount(0);
  await row.getByRole('button', { name: 'Desactivar' }).click();
  await expect(row.getByText('Inactivo')).toBeVisible();
  await employeePage.reload();
  await expect(employeePage.getByRole('heading', { name: 'Ingresá a tu taller' })).toBeVisible();
  await employeePage.close();

  await page.getByRole('button', { name: 'Actividad' }).click();
  await expect(page.getByRole('heading', { name: 'Actividad reciente' })).toBeVisible();
  await expect(page.getByText('user created')).toBeVisible();
  await page.getByRole('button', { name: 'Configuración' }).click();
  await expect(page.getByRole('heading', { name: 'Configuración' })).toBeVisible();
  await expect(page.getByLabel('Nombre del taller')).not.toHaveValue('');
  await expect(page.getByText('Los parámetros fiscales todavía no se pueden editar')).toBeVisible();

  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.getByRole('button', { name: 'Resumen' })).toBeVisible();
  await page.getByRole('button', { name: 'Cerrar sesión' }).click();
  await expect(page.getByRole('heading', { name: 'Ingresá a tu taller' })).toBeVisible();
});
