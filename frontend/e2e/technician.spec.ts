import { expect, test } from '@playwright/test';
import { newItem, newUser, ownerPage, signIn } from './support';

test.use({ storageState: { cookies: [], origins: [] } });

test("a technician works on work orders, but doesn't take tools in or correct stock", async ({
  page,
  browser,
}) => {
  const owner = await ownerPage(browser);
  const technician = await newUser(owner, 'technician');
  const item = await newItem(owner, 1);

  await signIn(page, technician.login, technician.password);

  await page.goto('/work-orders');
  await expect(page.locator('app-work-order-list input[type=search]')).toBeVisible();
  await expect(page.getByText('Нови радни налог')).toHaveCount(0);

  await page.goto('/work-orders/new');
  await expect(page).toHaveURL(/\/dashboard$/);

  await page.goto(`/inventory/items/${item.id}`);
  await expect(page.locator('app-stock-card')).toBeVisible();
  await expect(page.locator('#name')).toBeDisabled();
  await expect(page.getByText('Корекција стања')).toHaveCount(0);
});
