import { randomUUID } from 'node:crypto';
import { APIRequestContext, expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

const code = (prefix: string): string => unique(prefix).replace(' ', '-').toUpperCase();

type Id = { id: string };

function sender(request: APIRequestContext) {
  return async <T>(method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> => {
    const response = await request[method](`${api}${path}`, { headers: asAdmin, data });
    expect(response.ok(), `${method} ${path}: ${await response.text()}`).toBeTruthy();
    return (response.status() === 204 ? undefined : await response.json()) as T;
  };
}
type Send = ReturnType<typeof sender>;

/** A product with stock at the locations, sold and reserved, with a planned delivery note over it. */
async function delivery(
  send: Send,
  o: { product: string; carrier: string; places: Array<{ id: string; quantity: number }>; ordered: number },
) {
  const product = await send<Id>('post', '/products', { code: o.product, name: 'Pump', unit: 'pcs' });
  for (const zone of await send<Id[]>('get', '/price-zones')) {
    await send('post', `/products/${product.id}/prices`, { zone_id: zone.id, unit_price: '10', valid_from: '2020-01-01' });
  }
  for (const place of o.places) {
    await send('post', '/inventory/receipts', {
      id: randomUUID(), location_id: place.id, product_id: product.id, quantity: `${place.quantity}`,
    });
  }
  const { items: [customer] } = await send<{ items: Id[] }>('get', '/customers?limit=1');
  const quotation = await send<Id>('post', '/quotations', {
    customer_id: customer.id,
    lines: [{ product_id: product.id, quantity: `${o.ordered}` }],
  });
  await send('post', `/quotations/${quotation.id}/send`, {});
  const order = await send<{ order: Id; lines: Id[] }>('post', `/quotations/${quotation.id}/convert`, {
    customer_reference: 'E2E',
  });
  await send('post', `/orders/${order.order.id}/send`, {});
  await send('post', `/orders/${order.order.id}/confirm`, {});
  await send('put', `/inventory/order-lines/${order.lines[0].id}/reservation`, { quantity: `${o.ordered}` });
  return send<Id & { number: string }>('post', `/orders/${order.order.id}/deliveries`, { carrier: o.carrier });
}

const scan = async (page: Page, prompt: string, text: string): Promise<void> => {
  const field = page.getByLabel(prompt, { exact: true });
  await field.fill(text);
  await field.press('Enter');
};

test('a delivery is planned, picked by scanning, comes up short, is packed and shipped', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const wh = code('PW');
  const warehouse = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Picking' });

  await signInAsAdmin(page);
  // The zone and the pick order of a location.
  await page.goto('/app/stock/warehouses');
  const place = await send<Id>('post', '/inventory/locations', { warehouse_id: warehouse.id, code: 'A-01' });
  await page.reload();
  await page.locator(`[data-target="location-edit-${place.id}"]`).click();
  await page.locator('[data-target="location-zone"]').fill('FRONT');
  await page.locator('[data-target="location-sequence"]').fill('10');
  await page.locator('[data-target="location-modal-submit"]').click();
  await expect(page.getByText('Saved location A-01.')).toBeVisible();
  const [{ locations }] = (await send<Array<{ id: string; locations: Array<Record<string, unknown>> }>>(
    'get',
    '/inventory/warehouses',
  )).filter((w) => w.id === warehouse.id);
  expect(locations[0]).toMatchObject({ zone: 'FRONT', pick_sequence: 10 });

  const carrier = code('CARRIER');
  const pump = code('PUMP');
  const note = await delivery(send, { product: pump, carrier, places: [{ id: place.id, quantity: 5 }], ordered: 5 });

  // The planner makes a list of it.
  await openModule(page, 'nav-delivery', /\/app\/delivery$/);
  await page.locator('[data-target="pick-lists-link"]').click();
  await page.locator('[data-target="pick-plan"]').click();
  await page.getByLabel('Carrier', { exact: true }).fill(carrier);
  await page.getByLabel('Carrier', { exact: true }).press('Tab');
  await expect(page.getByRole('row')).toHaveCount(2);
  await page.getByLabel(`Select ${note.number}`).check();
  await page.getByRole('button', { name: 'Make pick lists (1)' }).click();
  const dialog = page.getByRole('dialog', { name: 'Make pick lists' });
  await dialog.locator('[data-target="wave-create"]').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByText('Nothing to pick.')).toBeVisible();
  await page.locator('[data-target="wave-made"]').getByRole('link').click();

  // The note says so, and its lines are closed.
  const listUrl = page.url();
  await page.goto(`/app/delivery/${note.id}`);
  await expect(page.locator('[data-target="being-picked"]')).toContainText('Still to be picked from a pick list: 1');
  await expect(page.locator('[data-target="delivery-ship"]')).toBeDisabled();
  await expect(page.locator('[data-target^="delivery-line-qty-"]')).toHaveCount(0);
  await page.goto(listUrl);

  // The picker walks with a phone: the place, four of the five, and the fifth is not there.
  await page.setViewportSize({ width: 412, height: 915 });
  const pick = page.locator('[data-target="pick-page"]');
  await expect(pick.locator('[data-target="pick-progress"]')).toContainText('0 of 1 done');
  await page.getByRole('button', { name: 'I pick this list' }).click();
  await expect(pick.locator('[data-target="pick-progress"]')).not.toContainText('anybody');
  const atPlace = `Scan location ${wh}/A-01`;
  await scan(page, atPlace, pump);
  await expect(page.locator('[data-target="scan-error"]')).toHaveText(`First scan the location ${wh}/A-01.`);
  await scan(page, atPlace, 'NO-SUCH-CODE');
  await expect(page.locator('[data-target="scan-error"]')).toBeVisible();
  await scan(page, atPlace, `${wh}-A-01`);
  await expect(pick.getByText('You are here')).toBeVisible();
  // Three scans right after each other: the first answer is held until the others are in.
  let release!: () => void;
  const released = new Promise<void>((resolve) => (release = resolve));
  let asked = 0;
  await page.route('**/api/v1/inventory/scan*', async (route) => {
    asked += 1;
    if (asked === 1) await released;
    await route.continue();
  });
  for (let n = 0; n < 3; n += 1) await scan(page, `Scan ${pump}`, pump);
  await expect.poll(() => asked).toBe(1);
  await expect(page.locator('[data-target="pick-counted"]')).toHaveCount(0);
  release();
  await expect(page.locator('[data-target="pick-counted"]')).toHaveText('3 of 5 pcs scanned');
  expect(asked).toBe(3);
  await page.unroute('**/api/v1/inventory/scan*');
  // The separator that a GS1 code starts with counts too while no field has the focus.
  await pick.getByRole('heading', { level: 1 }).click();
  await expect(page.locator('[data-target="scan-field"]')).not.toBeFocused();
  const gs1 = page.waitForRequest((r) => r.url().includes('/inventory/scan'));
  await page.keyboard.press('Control+BracketRight');
  await page.keyboard.type('240NOTHING');
  await page.keyboard.press('Enter');
  expect(decodeURIComponent((await gs1).url())).toContain('\u001d240NOTHING');
  await expect(page.locator('[data-target="scan-error"]')).toBeVisible();
  // A scanner types while a heading was tapped and no field has the focus.
  await pick.getByRole('heading', { level: 1 }).click();
  await page.keyboard.type(pump);
  await page.keyboard.press('Enter');
  await expect(page.locator('[data-target="pick-counted"]')).toHaveText('4 of 5 pcs scanned');
  await page.locator('[data-target="pick-less"]').click();
  const less = page.getByRole('dialog', { name: `${pump} · Less found` });
  await expect(less.locator('[data-target="short-quantity"]')).toHaveValue('4');
  await less.locator('[data-target="short-quantity"]').fill('6');
  await less.locator('[data-target="short-save"]').click();
  await expect(less.getByRole('alert')).toHaveText('More than asked: only 5 pcs to pick.');
  await less.locator('[data-target="short-quantity"]').fill('4');
  await less.locator('[data-target="short-reason"]').selectOption('damaged');
  await less.locator('[data-target="short-save"]').click();
  await expect(page.locator('[data-target="pick-done"]')).toContainText('Everything on this list is done.');
  await expect(pick.getByRole('listitem')).toContainText('short: 4 of 5 picked · Damaged');

  // Packed, with an SSCC of the carrier, and shipped with its tracking number.
  await page.getByRole('link', { name: `Pack ${note.number}` }).click();
  const pack = page.locator('[data-target="pack-page"]');
  await expect(pack.getByText('0 of 4 pcs packed')).toBeVisible();
  await scan(page, 'Scan into package 1', pump);
  await expect(pack.getByText('1 of 4 pcs packed')).toBeVisible();
  await expect(page.locator('[data-target="pack-ship"]')).toBeDisabled();
  await page.getByRole('button', { name: 'Rest in package 1' }).click();
  await expect(pack.getByText('4 of 4 pcs packed')).toBeVisible();
  await expect(page.locator('[data-target="scan-ok"]')).toHaveText('Everything is packed.');
  await page.getByRole('button', { name: 'Edit package 1' }).click();
  const edit = page.getByRole('dialog', { name: 'Package 1' });
  await expect(edit.locator('[data-target="package-sscc"]')).toBeFocused();
  const digits = Date.now().toString().padStart(17, '5');
  const sum = [...digits].reduce((s, d, i) => s + Number(d) * (i % 2 === 0 ? 3 : 1), 0);
  const sscc = `${digits}${(10 - (sum % 10)) % 10}`;
  await page.keyboard.type(sscc);
  await page.keyboard.press('Enter');
  await edit.locator('[data-target="package-weight"]').fill('12,5');
  await edit.locator('[data-target="package-save"]').click();
  await expect(pack.getByText(`12.5 kg · SSCC ${sscc}`)).toBeVisible();

  for (const [button, name] of [['packing-slips', 'packing'], ['package-labels', 'labels']]) {
    const file = page.waitForEvent('download');
    await page.locator(`[data-target="${button}"]`).click();
    if (name === 'labels') await page.getByRole('button', { name: '100 × 50 mm' }).click();
    expect((await file).suggestedFilename()).toBe(`${note.number}-${name}.pdf`);
    await expect(page.locator('[data-target="scan-ok"]')).toContainText(`-${name}.pdf`);
  }

  await page.locator('[data-target="pack-ship"]').click();
  await page.keyboard.type('JJBE0001');
  await page.locator('[data-target="ship-confirm"]').click();
  await expect(page.locator('[data-target="pack-summary"]')).toContainText('shipped');
  await expect(page.locator('[data-target="pack-summary"]')).toContainText('JJBE0001');
  await expect(page.locator('[data-target="scan-field"]')).toHaveCount(0);
  const shipped = await send<{ status: string; tracking_number: string; carrier: string; lines: Array<{ quantity: string }> }>(
    'get',
    `/deliveries/${note.id}`,
  );
  expect(shipped).toMatchObject({ status: 'shipped', tracking_number: 'JJBE0001', carrier });
  expect(shipped.lines.map((l) => Number(l.quantity))).toEqual([4]);
  errors.assertClean();
});

test('what is missing is looked for elsewhere, by hand, and a list is closed', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const wh = code('PE');
  const warehouse = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Elsewhere' });
  const places: Id[] = [];
  for (const [n, name] of ['A-01', 'B-01'].entries()) {
    places.push(await send<Id>('post', '/inventory/locations', {
      warehouse_id: warehouse.id, code: name, pick_sequence: n + 1,
    }));
  }
  const pump = code('ELSE');
  const note = await delivery(send, {
    product: pump, carrier: '', places: [{ id: places[0].id, quantity: 5 }], ordered: 5,
  });
  const line = await send<{ lines: Array<{ product_id: string }> }>('get', `/deliveries/${note.id}`);
  await send('post', '/inventory/receipts', {
    id: randomUUID(), location_id: places[1].id, product_id: line.lines[0].product_id, quantity: '3',
  });
  const [list] = await send<Array<Id & { number: string }>>('post', '/pick-lists', { delivery_note_ids: [note.id] });

  await signInAsAdmin(page);
  await page.goto('/app/delivery/pick-lists');
  await page.getByRole('link', { name: list.number, exact: true }).click();
  await page.locator('[data-target="pick-less"]').click();
  const less = page.getByRole('dialog', { name: `${pump} · Less found` });
  await less.locator('[data-target="short-quantity"]').fill('2');
  await less.locator('[data-target="short-reallocate"]').check();
  await less.locator('[data-target="short-save"]').click();
  await expect(page.locator('[data-target="scan-ok"]')).toHaveText('3 pcs found elsewhere and added to the list');
  await expect(page.locator('[data-target="pick-current"]')).toContainText(`${wh}/B-01`);
  await page.locator('[data-target="pick-close"]').click();
  await page.locator('[data-target="pick-close-confirm"]').click();
  await expect(page.getByRole('list', { name: 'Picks' }).getByRole('listitem').last()).toContainText('released');
  await expect(page.locator('[data-target="scan-field"]')).toHaveCount(0);
  errors.assertClean();
});

test('the GS1 company prefix makes the SSCC of a package', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const warehouse = await send<Id>('post', '/inventory/warehouses', { code: code('PS'), name: 'Labels' });
  const place = await send<Id>('post', '/inventory/locations', { warehouse_id: warehouse.id, code: 'A-01' });
  const note = await delivery(send, {
    product: code('LABEL'), carrier: '', places: [{ id: place.id, quantity: 1 }], ordered: 1,
  });

  await signInAsAdmin(page);
  await page.goto('/app/delivery/settings');
  await page.locator('[data-target="delivery-gs1-prefix"]').fill('541234567');
  await page.locator('[data-target="delivery-settings-save"]').click();
  await expect(page.getByText('Saved delivery settings.')).toBeVisible();

  await page.goto(`/app/delivery/${note.id}`);
  await page.locator('[data-target="delivery-pack"]').click();
  await page.locator('[data-target="package-new"]').click();
  await expect(page.locator('[data-target="pack-ship"]')).toBeDisabled();
  await page.getByRole('button', { name: 'Edit package 1' }).click();
  await page.locator('[data-target="package-sscc-generate"]').check();
  await page.locator('[data-target="package-save"]').click();
  await expect(page.getByRole('article', { name: 'Package 1' })).toContainText(/SSCC \d541234567\d{8}/);
  await page.getByRole('button', { name: 'Rest in package 1' }).click();
  await page.getByRole('button', { name: /^Take out 1 pcs/ }).click();
  await expect(page.getByRole('article', { name: 'Package 1' })).toContainText('Empty');
  await page.getByRole('button', { name: 'Remove package 1' }).click();
  await expect(page.getByRole('article')).toHaveCount(0);
  await expect(page.locator('[data-target="pack-ship"]')).toBeEnabled();
  errors.assertClean();
});
