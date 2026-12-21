import { expect, test } from '@playwright/test';

test('shows the honest foundation state without exposing unfinished modules', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Fundación del taller, con datos confiables.' })).toBeVisible();
  await expect(page.getByText('Fundación en progreso')).toBeVisible();
  await expect(page.getByRole('link')).toHaveCount(0);
});
