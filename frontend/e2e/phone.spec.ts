import { expect, test } from '@playwright/test';
import { noSidewaysScroll } from './support';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

for (const path of ['/dashboard', '/work-orders', '/clients', '/assets', '/inventory/items']) {
  test(`${path} fits a phone without scrolling sideways`, async ({ page }) => {
    await page.goto(path);
    await page.waitForLoadState('networkidle');
    await expect(page.locator('app-header')).toBeVisible();

    expect(await noSidewaysScroll(page)).toBe(true);
  });
}
