import { randomUUID } from 'node:crypto';
import { expect, Page, test } from '@playwright/test';
import { API_PORT } from '../playwright.config';
import { boot, field, railTo, tree, typeInto } from './flutter';

// Runs after the tutorial (files run in the order of their names), which wants an empty stock to begin with.
const api = `http://127.0.0.1:${API_PORT}/api/v1`;
const headers = { 'x-dev-user': 'admin@example.com' };

/**
 * What a wedge scanner does: types the code and presses Enter. The field keeps the focus after a scan, so
 * only the first one clicks it: a click on a focused field would send the keys to a stale element.
 */
async function scan(page: Page, label: string, code: string) {
  // An empty field has its hint in its name too.
  const input = page.getByRole('textbox', { name: new RegExp(`^${label}`) });
  await expect(input).toBeVisible();
  const focused = await expect(input).toBeFocused({ timeout: 3_000 }).then(() => true, () => false);
  if (focused) {
    await page.keyboard.type(code, { delay: 25 });
    await expect(input).toHaveValue(code);
  } else {
    await typeInto(input, code);
  }
  await page.keyboard.press('Enter');
}

/** Waits for a text; rows and cards are one label in the semantics tree, which getByText does not look in. */
async function seen(page: Page, text: string) {
  await expect.poll(() => tree(page), { timeout: 15_000 }).toContain(text);
}

test('a delivery is picked by scanning, comes up short, is packed and shipped', async ({ page, request }) => {
  test.setTimeout(240_000);
  const send = async (method: 'post' | 'put', uri: string, data: object) => {
    const r = await request[method](`${api}${uri}`, { headers, data });
    expect(r.ok(), `${uri}: ${await r.text()}`).toBe(true);
    return r.json();
  };

  // An order of five, reserved at one place, with a delivery note over it.
  const product = await send('post', '/products', { code: 'E2E-PUMP', name: 'Pump for picking', unit: 'pcs' });
  for (const zone of await (await request.get(`${api}/price-zones`, { headers })).json()) {
    await send('post', `/products/${product.id}/prices`, { zone_id: zone.id, unit_price: '10', valid_from: '2020-01-01' });
  }
  const warehouse = await send('post', '/inventory/warehouses', { code: 'E2E', name: 'Picking' });
  const place = await send('post', '/inventory/locations', {
    warehouse_id: warehouse.id, code: 'A-01', zone: 'FRONT', pick_sequence: 10,
  });
  await send('post', '/inventory/receipts', {
    id: randomUUID(), location_id: place.id, product_id: product.id, quantity: '5',
  });
  const quotation = await send('post', '/quotations', {
    customer_id: '00000000-0000-7000-8000-000000000401',
    lines: [{ product_id: product.id, quantity: '5' }],
  });
  await send('post', `/quotations/${quotation.id}/send`, {});
  const order = await send('post', `/quotations/${quotation.id}/convert`, { customer_reference: 'E2E' });
  await send('post', `/orders/${order.order.id}/send`, {});
  await send('post', `/orders/${order.order.id}/confirm`, {});
  await send('put', `/inventory/order-lines/${order.lines[0].id}/reservation`, { quantity: '5' });
  const note = await send('post', `/orders/${order.order.id}/deliveries`, { carrier: 'E2E Express' });

  // The planner makes a list of it.
  await boot(page);
  const later = page.getByRole('button', { name: 'Not now' });
  await later.click({ timeout: 5_000 }).catch(() => {});
  await railTo(page, 'Deliveries');
  await page.getByRole('button', { name: 'Pick lists', exact: true }).click();
  await page.getByRole('button', { name: 'Plan picking', exact: true }).click();
  await typeInto(field(page, 'Carrier'), 'E2E Express');
  await page.keyboard.press('Enter');
  await page.getByRole('checkbox', { name: `Select ${note.number}` }).click();
  await page.getByRole('button', { name: 'Make pick lists (1)', exact: true }).click();
  const made = page.waitForResponse((r) => r.request().method() === 'POST' && r.url().endsWith('/pick-lists'));
  await page.getByRole('button', { name: 'Make pick lists', exact: true }).last().click();
  const [list] = await (await made).json();

  // The picker walks with a phone: the place, four of the five, and the fifth is not there.
  await page.getByRole('button', { name: list.number }).click();
  await page.setViewportSize({ width: 412, height: 915 });
  await scan(page, 'Scan location E2E/A-01', place.barcode);
  for (let i = 0; i < 4; i++) {
    await scan(page, 'Scan E2E-PUMP', 'E2E-PUMP');
    await seen(page, `${i + 1} of 5 pcs scanned`);
  }
  await page.getByRole('button', { name: 'Less found', exact: true }).click();
  await expect(field(page, 'How much did you pick?')).toHaveValue('4');
  await page.getByRole('button', { name: 'Confirm', exact: true }).click();
  await seen(page, 'Everything on this list is done.');

  // Packed, with an SSCC of the carrier, and shipped with its tracking number.
  await page.getByRole('button', { name: /^Pack/ }).last().click();
  await seen(page, '0 of 4 pcs packed');
  await scan(page, 'Scan into package 1', 'E2E-PUMP');
  await seen(page, '1 of 4 pcs packed');
  await page.getByRole('button', { name: 'Rest in package 1', exact: true }).click();
  await seen(page, '4 of 4 pcs packed');
  await page.getByRole('button', { name: 'Edit', exact: true }).click();
  await typeInto(field(page, 'Weight (kg)'), '12.5');
  await typeInto(field(page, 'SSCC'), '541234567000000018');
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await seen(page, '12,5 kg · SSCC 541234567000000018');
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.getByRole('button', { name: 'Ship', exact: true }).click();
  await typeInto(field(page, 'Tracking number'), 'JJBE0001');
  await page.getByRole('button', { name: 'Ship', exact: true }).last().click();
  await seen(page, `${note.number} · shipped`);
  await seen(page, 'JJBE0001');

  const shipped = await (await request.get(`${api}/deliveries/${note.id}`, { headers })).json();
  expect(shipped).toMatchObject({ status: 'shipped', tracking_number: 'JJBE0001', carrier: 'E2E Express' });
  expect(shipped.lines.map((l: { quantity: string }) => Number(l.quantity))).toEqual([4]);
});
