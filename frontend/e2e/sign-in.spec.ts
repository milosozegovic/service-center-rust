import { expect, test } from '@playwright/test';
import { newUser, ownerPage, stamp } from './support';

test.use({ storageState: { cookies: [], origins: [] } });

test('a wrong password is refused', async ({ page }) => {
  await page.goto('/login');
  await page.locator('#login').fill(`nobody-${stamp()}`);
  await page.locator('#password').fill('wrong');
  await page.getByRole('button', { name: 'Пријави се' }).click();

  await expect(page.getByText('Погрешни подаци за пријаву.')).toBeVisible();
  await expect(page).toHaveURL(/\/login$/);
});

test('signing in returns to the page asked for, and signing out ends the session', async ({
  page,
  browser,
}) => {
  const user = await newUser(await ownerPage(browser), 'front_desk');

  await page.goto('/clients');
  await expect(page).toHaveURL(/\/login\?returnUrl=%2Fclients$/);

  await page.locator('#login').fill(user.login);
  await page.locator('#password').fill(user.password);
  await page.getByRole('button', { name: 'Пријави се' }).click();
  await expect(page).toHaveURL(/\/clients$/);

  await page.locator('app-header button:has(p-avatar)').click();
  await page.getByRole('menuitem', { name: 'Одјава' }).click();
  await expect(page).toHaveURL(/\/login$/);

  await page.goto('/dashboard');
  await expect(page).toHaveURL(/\/login\?returnUrl=%2Fdashboard$/);
});
