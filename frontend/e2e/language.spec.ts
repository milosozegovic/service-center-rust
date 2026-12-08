import { expect, test } from '@playwright/test';
import { newUser, ownerPage, signIn } from './support';

test.use({ storageState: { cookies: [], origins: [] } });

test('a user switches to Latin and back', async ({ page, browser }) => {
  const user = await newUser(await ownerPage(browser), 'front_desk');
  await signIn(page, user.login, user.password);

  const switcher = page.locator('app-language-switcher button');
  await expect(switcher).toHaveText('Ћирилица');

  await switcher.click();
  await page.getByRole('menuitem', { name: 'Latinica' }).click();
  await expect(page.locator('app-main-menu')).toContainText('Kontrolna tabla');
  await expect(page.locator('html')).toHaveAttribute('lang', 'sr-Latn');
  await expect(switcher).toHaveText('Latinica');

  await switcher.click();
  await page.getByRole('menuitem', { name: 'Ћирилица' }).click();
  await expect(page.locator('app-main-menu')).toContainText('Контролна табла');
});
