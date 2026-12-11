import { Browser, expect, Locator, Page, test } from '@playwright/test';

export const OWNER = {
  login: process.env['E2E_LOGIN'] ?? 'admin',
  password: process.env['E2E_PASSWORD'] ?? 'password',
};

/** The owner's session, saved by auth.setup.ts and used by every test unless it signs in itself. */
export const OWNER_STATE = 'e2e/.auth/owner.json';

/** Tests make their own data, named with this, so they don't depend on what's in the database already. */
export function stamp(): string {
  return `${Date.now().toString(36)}${Math.floor(Math.random() * 900 + 100)}`;
}

/**
 * A JSON call in the page's session. Like the SPA, it sends the XSRF cookie back as a header, which the API's
 * `PreventRequestForgery` checks, and a Referer, as the SPA's requests have.
 */
export async function api<T = any>(
  page: Page,
  method: string,
  path: string,
  data?: unknown,
): Promise<T> {
  const xsrf = (await page.context().cookies()).find((cookie) => cookie.name === 'XSRF-TOKEN');
  const response = await page.request.fetch(path, {
    method,
    data,
    headers: {
      Accept: 'application/json',
      'X-XSRF-TOKEN': decodeURIComponent(xsrf?.value ?? ''),
      Referer: `${test.info().project.use.baseURL}/`,
    },
  });

  expect(response.ok(), `${method} ${path}: ${response.status()} ${await response.text()}`).toBe(
    true,
  );

  return response.status() === 204 ? (undefined as T) : (await response.json()).data;
}

/** A page signed in as the owner, for setting data up while the test's own page is someone else's. */
export async function ownerPage(browser: Browser): Promise<Page> {
  const context = await browser.newContext({ storageState: OWNER_STATE, ignoreHTTPSErrors: true });

  return context.newPage();
}

export async function signIn(page: Page, login: string, password: string): Promise<void> {
  await page.goto('/login');
  await page.locator('#login').fill(login);
  await page.locator('#password').fill(password);
  await page.getByRole('button', { name: 'Пријави се' }).click();
  await expect(page).toHaveURL(/\/dashboard$/);
}

export async function newUser(
  owner: Page,
  role: string,
): Promise<{ login: string; password: string }> {
  const user = { login: `e2e-${role.replace('_', '-')}-${stamp()}`, password: 'lozinka-e2e' };

  await api(owner, 'POST', '/api/users', {
    name: `Тест ${role} ${stamp()}`,
    username: user.login,
    role,
    password: user.password,
  });

  return user;
}

/** A client with one tool, as intake needs. */
export async function newTool(owner: Page): Promise<{ clientId: number; assetId: number }> {
  const client = await api(owner, 'POST', '/api/clients', {
    type: 'person',
    name: `Е2Е Клијент ${stamp()}`,
  });
  const [type] = await api<{ id: number }[]>(owner, 'GET', '/api/asset-types');
  const asset = await api(owner, 'POST', '/api/assets', {
    client_id: client.id,
    asset_type_id: type.id,
    brand: 'Makita',
    model: 'GA9020',
  });

  return { clientId: client.id, assetId: asset.id };
}

/** An item priced 10,00 KM with VAT, with stock received at the first location. */
export async function newItem(
  owner: Page,
  stock = 0,
): Promise<{ id: number; name: string; partNumber: string }> {
  const partNumber = `E2E-${stamp()}`;
  const item = await api(owner, 'POST', '/api/items', {
    name: `Е2Е лежај ${partNumber}`,
    unit: 'ком',
    part_number: partNumber,
    price: 10,
    price_includes_vat: true,
  });

  if (stock) {
    await api(owner, 'POST', '/api/receipts', {
      lines: [{ item_id: item.id, quantity: stock, unit_cost: 5 }],
    });
  }

  return { id: item.id, name: item.name, partNumber };
}

export async function stockOf(owner: Page, itemId: number): Promise<number> {
  const item = await api(owner, 'GET', `/api/items/${itemId}`);

  return Number(item.stock_levels[0]?.quantity ?? 0);
}

/** PrimeNG's select: opened by clicking the component, the option picked from its overlay. */
export async function choose(page: Page, select: Locator, option: string): Promise<void> {
  await select.click();
  await page.getByRole('option', { name: option, exact: true }).click();
}

export async function noSidewaysScroll(page: Page): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
}
