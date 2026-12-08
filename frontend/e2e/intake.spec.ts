import { expect, test } from '@playwright/test';
import { api, choose, stamp } from './support';

test('takes a tool in with a new client and tool from the drawers, prints the slip, then moves it on', async ({
  page,
}) => {
  const client = `Е2Е Клијент ${stamp()}`;

  await page.goto('/work-orders/new');
  await page.locator('#client').pressSequentially(client);
  await page.locator('app-client-picker').getByRole('button', { name: 'Нови клијент' }).click();
  await expect(page.locator('#new-client-name')).toHaveValue(client);
  await page.locator('#new-client-phone').fill('065 111-222');
  await page.locator('.p-drawer button[type=submit]').click();
  await expect(page.locator('.p-drawer')).toHaveCount(0);
  await expect(page.locator('#client')).toHaveValue(client);

  await page.locator('app-asset-picker').getByRole('button', { name: 'Нови алат' }).click();
  await choose(page, page.locator('.p-drawer p-select:has(#new-asset-type)'), 'Угаона брусилица');
  await page.locator('#new-asset-brand').fill('Makita');
  await page.locator('#new-asset-model').fill('GA9020');
  await page.locator('.p-drawer button[type=submit]').click();
  await expect(page.locator('.p-drawer')).toHaveCount(0);
  await expect(page.locator('p-select:has(#asset)')).toContainText('Makita GA9020');

  await page.locator('#fault_description').fill('Варничи и губи снагу');
  await page.locator('app-work-order-form button[type=submit]').click();
  await expect(page).toHaveURL(/\/work-orders\/\d+$/);
  await expect(page.getByText(/Радни налог \S+ је отворен\./)).toBeVisible();

  // the PDF opens in a new tab; headless Chrome downloads it instead of showing it
  const [slip] = await Promise.all([
    page.context().waitForEvent('response', (response) => response.url().endsWith('/intake-slip')),
    page.getByRole('link', { name: 'Пријемни лист' }).click(),
  ]);
  expect(slip.status()).toBe(200);
  expect(slip.headers()['content-type']).toBe('application/pdf');

  await choose(page, page.locator('p-select:has(#status)'), 'Дијагностика');

  const id = page.url().split('/').pop();
  await expect
    .poll(async () => (await api(page, 'GET', `/api/work-orders/${id}`)).status_changes.length)
    .toBe(2);
});
