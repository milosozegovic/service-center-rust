import { expect, test } from '@playwright/test';
import { newItem, stockOf } from './support';

test('receiving goods adds them to stock', async ({ page }) => {
  const item = await newItem(page);

  await page.goto(`/inventory/receipts/new?item=${item.id}`);
  await expect(page.locator('#line-item-0')).toHaveValue(item.name);

  await page.locator('#line-quantity-0').pressSequentially('4');
  await page.locator('#line-cost-0').pressSequentially('4,35');
  await expect(page.locator('app-receipt-form')).toContainText('17,40');

  await page.locator('app-receipt-form button[type=submit]').click();
  await expect(page).toHaveURL(/\/inventory\/receipts\/\d+$/);

  expect(await stockOf(page, item.id)).toBe(4);
});
