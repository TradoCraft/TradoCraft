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

/** A warehouse with a picking location that holds 12 at most, and two storage locations. */
async function warehouse(send: Send) {
  const wh = code('RP');
  const { id } = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Replenish' });
  const location = (name: string, more: object) =>
    send<Id>('post', '/inventory/locations', { warehouse_id: id, code: name, ...more });
  return {
    id,
    code: wh,
    face: await location('F-01', { purpose: 'picking', max_quantity: '12' }),
    a: await location('S-01', { pick_sequence: 1 }),
    b: await location('S-02', { pick_sequence: 2 }),
  };
}

async function product(send: Send, more: object = {}) {
  const sku = code('GOODS');
  const { id } = await send<Id>('post', '/products', { code: sku, name: 'Goods', unit: 'pcs', ...more });
  return { id, code: sku };
}

const receive = (send: Send, location: string, goods: string, quantity: number, more: object = {}) =>
  send('post', '/inventory/receipts', {
    id: randomUUID(), location_id: location, product_id: goods, quantity: `${quantity}`, ...more,
  });

const level = (send: Send, location: string, goods: string, min: number, max: number) =>
  send<Id>('post', '/inventory/replenishment/levels', {
    location_id: location, product_id: goods, min_quantity: `${min}`, max_quantity: `${max}`,
  });

const stock = async (send: Send, goods: string): Promise<Record<string, number>> => {
  const { items } = await send<{ items: Array<{ location: string; on_hand: string }> }>(
    'get',
    `/inventory/stock?product_id=${goods}`,
  );
  return Object.fromEntries(items.map((r) => [r.location.split('/')[1], Number(r.on_hand)]));
};

const scan = async (page: Page, text: string): Promise<void> => {
  const field = page.locator('[data-target="scan-field"]');
  await field.fill(text);
  await field.press('Enter');
};

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

test('a picking location is filled up to its maximum, by scanning and by hand', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  // With one warehouse there is nothing to choose.
  await warehouse(send);
  const wh = await warehouse(send);
  const goods = await product(send);
  await receive(send, wh.a.id, goods.id, 8);
  await receive(send, wh.b.id, goods.id, 5);

  await signInAsAdmin(page);
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-replenishment').click();
  await at(page, 'replenishment-warehouse').selectOption(wh.id);
  await expect(at(page, 'replenishment-empty')).toHaveText('No minimum or maximum is set yet.');

  // The page with the levels opens on the same warehouse, and the way back does too.
  await at(page, 'replenishment-levels').click();
  await expect(at(page, 'levels-warehouse')).toHaveValue(wh.id);
  await at(page, 'level-new').click();
  let dialog = page.getByRole('dialog', { name: 'Add product' });
  await dialog.getByLabel('Product', { exact: true }).fill(goods.code);
  await dialog.getByRole('option', { name: goods.code }).click();
  await expect(at(page, 'level-location')).toHaveValue(wh.face.id);
  await dialog.getByLabel('Minimum (pcs)').fill('10');
  await dialog.getByLabel('Maximum (pcs)').fill('9');
  await at(page, 'level-save').click();
  await expect(dialog.getByRole('alert')).toHaveText('Enter a minimum above 0 and a maximum that is not lower.');
  await dialog.getByLabel('Minimum (pcs)').fill('9');
  await dialog.getByLabel('Maximum (pcs)').fill('10');
  await at(page, 'level-save').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('row', { name: goods.code })).toContainText(`${wh.code}/F-01`);
  await page.getByRole('link', { name: '← Fill picking locations' }).click();
  await expect(at(page, 'replenishment-warehouse')).toHaveValue(wh.id);

  // With a phone: what the first storage location has, and the rest from the next.
  await page.setViewportSize({ width: 412, height: 915 });
  const lines = at(page, 'replenishment-lines');
  await expect(lines.getByRole('listitem')).toHaveCount(2);
  await expect(lines).toContainText(`${wh.code}/S-01 → ${wh.code}/F-01`);
  await scan(page, `${wh.code}-F-01`);
  await expect(at(page, 'scan-error')).toHaveText('Scan or choose the goods first.');
  await scan(page, goods.code);
  await expect(at(page, 'scan-ok')).toHaveText(`${goods.code}: take it from ${wh.code}/S-01 to ${wh.code}/F-01`);
  await expect(at(page, 'replenishment-quantity')).toHaveValue('8');
  await expect(at(page, 'replenishment-current')).toContainText('holds 0 pcs, minimum 9 pcs');
  await scan(page, `${wh.code}-F-01`);
  await expect(at(page, 'scan-ok')).toHaveText(`8 pcs ${goods.code} moved to ${wh.code}/F-01`);

  // The code of a storage location shows what to take there; a little over the maximum is fine.
  await expect(at(page, 'replenishment-current')).toHaveCount(0);
  await scan(page, `${wh.code}-S-02`);
  await expect(at(page, 'replenishment-quantity')).toHaveValue('2');
  await at(page, 'replenishment-quantity').fill('3');
  await at(page, 'replenishment-confirm').click();
  await expect(page.getByText(`3 pcs ${goods.code} moved to ${wh.code}/F-01`)).toBeVisible();
  await expect(at(page, 'replenishment-empty')).toHaveText('No location with a minimum needs filling.');
  expect(await stock(send, goods.id)).toMatchObject({ 'F-01': 11, 'S-02': 2 });

  // The levels are changed and go away.
  await page.setViewportSize({ width: 1280, height: 900 });
  await at(page, 'replenishment-levels').click();
  await page.getByRole('button', { name: `Edit the levels of ${goods.code}` }).click();
  dialog = page.getByRole('dialog', { name: 'Minimum and maximum' });
  await expect(dialog.getByLabel('Product', { exact: true })).toHaveValue(`${goods.code} · Goods`);
  await expect(dialog.getByLabel('Minimum (pcs)')).toHaveValue('9');
  await dialog.getByLabel('Maximum (pcs)').fill('12');
  await at(page, 'level-save').click();
  await expect(page.getByRole('row', { name: goods.code })).toContainText('12 pcs');
  await page.getByRole('button', { name: `Delete the levels of ${goods.code}` }).click();
  await expect(page.getByText('No minimum or maximum is set yet.')).toBeVisible();
  errors.assertClean();
});

test('what cannot be filled says why, and what does not fit is refused', async ({ page, request }) => {
  const send = sender(request);
  const wh = await warehouse(send);
  const [none, much] = [await product(send), await product(send)];
  await receive(send, wh.a.id, much.id, 30);
  await level(send, wh.face.id, none.id, 2, 4);
  await level(send, wh.face.id, much.id, 10, 20);

  await signInAsAdmin(page);
  await page.goto(`/app/stock/replenishment?warehouse=${wh.id}`);
  const short = at(page, 'replenishment-short');
  await expect(short.getByRole('listitem').filter({ hasText: none.code })).toContainText('storage does not have enough free');
  await expect(short.getByRole('listitem').filter({ hasText: much.code })).toContainText('it does not fit here');
  await page.getByRole('button', { name: `Move 12 pcs ${much.code}` }).click();
  await at(page, 'replenishment-quantity').fill('13');
  await at(page, 'replenishment-confirm').click();
  await expect(at(page, 'scan-error')).toBeVisible();
  // It is still in hand, with what was typed.
  await expect(at(page, 'replenishment-quantity')).toHaveValue('13');
  await at(page, 'replenishment-quantity').fill('12');
  await at(page, 'replenishment-confirm').click();
  await expect(at(page, 'scan-ok')).toHaveText(`12 pcs ${much.code} moved to ${wh.code}/F-01`);
  expect(await stock(send, much.id)).toMatchObject({ 'F-01': 12, 'S-01': 18 });

  // A second level for the same product and place is refused in the dialog.
  await at(page, 'replenishment-levels').click();
  await at(page, 'level-new').click();
  const dialog = page.getByRole('dialog', { name: 'Add product' });
  await dialog.getByLabel('Product', { exact: true }).fill(much.code);
  await dialog.getByRole('option', { name: much.code }).click();
  await at(page, 'level-min').fill('1');
  await at(page, 'level-max').fill('2');
  await at(page, 'level-save').click();
  await expect(dialog.getByRole('alert')).toContainText('already has levels at this location');
});

test('a unit with a serial number is named before it is moved', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const wh = await warehouse(send);
  const goods = await product(send, { tracking: 'serial' });
  const serials = [code('SNA'), code('SNB')];
  for (const serial_number of serials) await receive(send, wh.a.id, goods.id, 1, { serial_number });
  await level(send, wh.face.id, goods.id, 2, 2);

  await signInAsAdmin(page);
  await page.goto(`/app/stock/replenishment?warehouse=${wh.id}`);
  await scan(page, goods.code);
  await expect(page.getByLabel('Scan the serial number')).toBeVisible();
  await scan(page, `${wh.code}-F-01`);
  await expect(at(page, 'scan-error')).toHaveText('Scan or choose the serial number first.');
  await scan(page, serials[1]);
  await scan(page, `${wh.code}-F-01`);
  await expect(at(page, 'scan-ok')).toHaveText(`1 pcs ${goods.code} moved to ${wh.code}/F-01`);
  // The one that is left stays in hand, to be named too.
  await at(page, 'replenishment-unit').selectOption({ label: serials[0] });
  await at(page, 'replenishment-confirm').click();
  await expect(at(page, 'replenishment-empty')).toBeVisible();
  expect(await stock(send, goods.id)).toMatchObject({ 'F-01': 2 });
  errors.assertClean();
});

test('a move without an answer is sent again as it was, also after leaving the page', async ({ page, request }) => {
  const send = sender(request);
  const wh = await warehouse(send);
  const goods = await product(send);
  await receive(send, wh.a.id, goods.id, 8);
  await level(send, wh.face.id, goods.id, 5, 6);
  await signInAsAdmin(page);
  await page.goto(`/app/stock/replenishment?warehouse=${wh.id}`);
  await page.getByRole('button', { name: `Move 6 pcs ${goods.code}` }).click();
  await at(page, 'replenishment-quantity').fill('1');

  // The server books it, and the answer gets lost.
  const ids: string[] = [];
  await page.route('**/api/v1/inventory/replenishment', async (route) => {
    if (route.request().method() !== 'POST') return route.fallback();
    ids.push(route.request().postDataJSON().id);
    await route.fetch();
    await route.abort();
  });
  await at(page, 'replenishment-confirm').click();
  await expect(at(page, 'replenishment-unanswered')).toBeVisible();
  await expect(at(page, 'replenishment-confirm')).toBeDisabled();
  await page.unroute('**/api/v1/inventory/replenishment');

  await page.getByRole('link', { name: '← Inventory' }).click();
  await at(page, 'stock-nav-replenishment').click();
  const again = page.waitForRequest((r) => r.method() === 'POST' && r.url().endsWith('/inventory/replenishment'));
  await at(page, 'replenishment-retry').click();
  ids.push((await again).postDataJSON().id);
  await expect(at(page, 'replenishment-unanswered')).toHaveCount(0);
  expect(ids[1]).toBe(ids[0]);
  expect(await stock(send, goods.id)).toMatchObject({ 'F-01': 1, 'S-01': 7 });

  // The list is read again after that answer; that does not hide why there are no warehouses.
  await at(page, 'replenishment-warehouse').selectOption(wh.id);
  await at(page, 'replenishment-levels').click();
  await expect(page.getByRole('heading', { name: 'Minimum and maximum' })).toBeVisible();
  await page.route('**/api/v1/inventory/warehouses', (route) => route.abort());
  const list = page.waitForResponse((r) => r.url().includes('/inventory/replenishment?warehouse_id='));
  await page.getByRole('link', { name: '← Fill picking locations' }).click();
  await (await list).finished();
  await page.waitForTimeout(300);
  await expect(at(page, 'replenishment-failed')).toBeVisible();
  await page.unroute('**/api/v1/inventory/warehouses');
  await page.getByRole('button', { name: 'Load again' }).click();
  await expect(at(page, 'replenishment-lines')).toBeVisible();
});
