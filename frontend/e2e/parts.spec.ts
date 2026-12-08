import { expect, test } from '@playwright/test';
import { api, choose, newItem, newTool, stockOf } from './support';

test('a part goes on a work order, reserved, and leaves stock when the work is done', async ({
  page,
}) => {
  const item = await newItem(page, 5);
  const tool = await newTool(page);
  const order = await api(page, 'POST', '/api/work-orders', {
    client_id: tool.clientId,
    asset_id: tool.assetId,
    fault_description: 'Не ради',
  });

  await page.goto(`/work-orders/${order.id}`);
  await page.getByRole('button', { name: 'Додај дио' }).click();

  const dialog = page.locator('.p-dialog');
  await dialog.locator('#line-item').pressSequentially(item.partNumber);
  await page.getByRole('option', { name: new RegExp(item.partNumber) }).click();
  await expect(dialog.locator('#line-price-gross')).toHaveValue(/10,00/);

  const quantity = dialog.locator('#line-quantity');
  await quantity.selectText();
  await quantity.pressSequentially('2');
  await dialog.getByRole('button', { name: 'Сачувај' }).click();

  await expect(page.locator('.p-dialog')).toHaveCount(0);
  await expect(page.locator('app-order-lines')).toContainText(item.name);
  await expect(page.locator('app-order-lines')).toContainText('20,00');

  const reserved = await api(page, 'GET', `/api/items/${item.id}`);
  expect(reserved.stock_levels[0]).toMatchObject({ quantity: '5.000', reserved: '2.000' });

  await choose(page, page.locator('p-select:has(#status)'), 'Поправљено');

  await expect.poll(() => stockOf(page, item.id)).toBe(3);
});
