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

/** A warehouse with a place where goods arrive and two where they are kept. */
async function warehouse(send: Send) {
  const wh = code('PA');
  const { id } = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Put away' });
  const location = (name: string, more: object) =>
    send<Id>('post', '/inventory/locations', { warehouse_id: id, code: name, ...more });
  return {
    id,
    code: wh,
    dock: await location('DOCK', { purpose: 'receiving' }),
    a: await location('A-01', { zone: 'BULK', pick_sequence: 1 }),
    b: await location('B-01', { zone: 'BULK', pick_sequence: 2 }),
  };
}

async function received(send: Send, location: string, quantity: number, more: object = {}) {
  const sku = code('GOODS');
  const product = await send<Id>('post', '/products', { code: sku, name: 'Goods', unit: 'pcs', ...more });
  await send('post', '/inventory/receipts', {
    id: randomUUID(), location_id: location, product_id: product.id, quantity: `${quantity}`,
  });
  return { id: product.id, code: sku };
}

const stock = async (send: Send, product: string): Promise<Record<string, number>> => {
  const { items } = await send<{ items: Array<{ location: string; on_hand: string }> }>(
    'get',
    `/inventory/stock?product_id=${product}`,
  );
  return Object.fromEntries(items.map((r) => [r.location.split('/')[1], Number(r.on_hand)]));
};

const scan = async (page: Page, text: string): Promise<void> => {
  const field = page.locator('[data-target="scan-field"]');
  await field.fill(text);
  await field.press('Enter');
};

test('received goods are put away by a rule, by scanning and by hand', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  // With one warehouse there is nothing to choose.
  await warehouse(send);
  const wh = await warehouse(send);
  const goods = await received(send, wh.dock.id, 5);

  await signInAsAdmin(page);
  // A location gets a limit and a type.
  await page.goto('/app/stock/warehouses');
  await page.locator(`[data-target="location-edit-${wh.a.id}"]`).click();
  const form = page.locator('[data-target="location-modal"]');
  await expect(form.locator('[data-target="location-purpose"]')).toHaveValue('storage');
  await form.locator('[data-target="location-purpose"]').selectOption('picking');
  await form.getByLabel('Most stock units').fill('3');
  await form.locator('[data-target="location-mixed-products"]').uncheck();
  await form.locator('[data-target="location-modal-submit"]').click();
  await expect(page.getByText('Saved location A-01.')).toBeVisible();
  await expect(page.locator(`[data-target="location-row-${wh.a.id}"]`)).toContainText('Picking');
  await expect(page.locator(`[data-target="location-row-${wh.a.id}"]`)).toContainText('BULK');
  const saved = async () => {
    const all = await send<Array<Id & { locations: Array<Id & Record<string, unknown>> }>>('get', '/inventory/warehouses');
    return all.find((w) => w.id === wh.id)!.locations.find((l) => l.id === wh.a.id)!;
  };
  expect(await saved()).toMatchObject({ purpose: 'picking', mixed_products: false, mixed_lots: true, zone: 'BULK' });
  expect(Number((await saved()).max_quantity)).toBe(3);

  // Nothing says where the goods go, until there is a rule.
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await page.locator('[data-target="stock-nav-put-away"]').click();
  await page.locator('[data-target="put-away-warehouse"]').selectOption(wh.id);
  await page.getByRole('button', { name: `Put away 5 pcs ${goods.code}` }).click();
  await expect(page.locator('[data-target="put-away-no-proposal"]')).toBeVisible();
  await page.locator('[data-target="put-away-confirm"]').click();
  await expect(page.locator('[data-target="scan-error"]')).toHaveText('Choose where it goes.');
  await page.locator('[data-target="put-away-rules"]').click();
  await expect(page.locator('[data-target="rules-warehouse"]')).toHaveValue(wh.id);
  await expect(page.getByText('There are no rules yet.')).toBeVisible();
  await page.locator('[data-target="rule-new"]').click();
  let dialog = page.getByRole('dialog', { name: 'New rule' });
  await dialog.locator('[data-target="rule-goods"]').selectOption('product');
  await dialog.locator('[data-target="rule-save"]').click();
  await expect(dialog.getByRole('alert')).toHaveText('Choose what the rule is for and where it goes.');
  await dialog.getByLabel('Product', { exact: true }).fill(goods.code);
  await dialog.getByRole('option', { name: goods.code }).click();
  await dialog.locator('[data-target="rule-place"]').selectOption({ label: 'Any place in zone BULK' });
  await dialog.locator('[data-target="rule-save"]').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('row', { name: goods.code })).toContainText('Any place in zone BULK');
  await page.getByRole('link', { name: '← Put away' }).click();

  // With a phone: three fit in the first place, the rest goes to the next.
  await page.setViewportSize({ width: 412, height: 915 });
  await page.locator('[data-target="put-away-warehouse"]').selectOption(wh.id);
  const lines = page.locator('[data-target="put-away-lines"]');
  await expect(lines).toContainText(`${wh.code}/DOCK → ${wh.code}/A-01 (3 pcs), ${wh.code}/B-01 (2 pcs)`);
  await scan(page, `${wh.code}-A-01`);
  await expect(page.locator('[data-target="scan-error"]')).toHaveText('Scan or choose the goods first.');
  await scan(page, goods.code);
  await expect(page.getByText(`Scan location ${wh.code}/A-01`).first()).toBeVisible();
  await expect(page.locator('[data-target="put-away-quantity"]')).toHaveValue('3');
  await scan(page, `${wh.code}-A-01`);
  await expect(page.locator('[data-target="scan-ok"]')).toHaveText(`3 pcs ${goods.code} put away at ${wh.code}/A-01`);
  // What is left is in hand, with a place of its own; another place asks for a second scan.
  await expect(page.locator('[data-target="put-away-quantity"]')).toHaveValue('2');
  await expect(page.locator('[data-target="put-away-place"]')).toHaveValue(wh.b.id);
  await scan(page, `${wh.code}-DOCK`);
  await expect(page.locator('[data-target="scan-error"]')).toContainText('Goods are not put away there');
  await scan(page, `${wh.code}-A-01`);
  await expect(page.locator('[data-target="scan-ok"]')).toContainText('is not the place that was proposed');
  await page.locator('[data-target="put-away-place"]').selectOption({ label: 'B-01' });
  await page.locator('[data-target="put-away-quantity"]').fill('9');
  await page.locator('[data-target="put-away-confirm"]').click();
  await expect(page.locator('[data-target="scan-error"]')).toHaveText('Only 2 pcs can be put away.');
  await page.locator('[data-target="put-away-quantity"]').fill('2');
  await page.locator('[data-target="put-away-confirm"]').click();
  await expect(page.locator('[data-target="scan-ok"]')).toHaveText(`2 pcs ${goods.code} put away at ${wh.code}/B-01`);
  await expect(page.locator('[data-target="put-away-empty"]')).toHaveText('Nothing is waiting to be put away.');
  expect(await stock(send, goods.id)).toMatchObject({ 'A-01': 3, 'B-01': 2 });

  // The rule is changed and goes away.
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.locator('[data-target="put-away-rules"]').click();
  await page.getByRole('button', { name: `Edit the rule for ${goods.code}` }).click();
  dialog = page.getByRole('dialog', { name: 'Put-away rule' });
  await expect(dialog.getByLabel('Product', { exact: true })).toHaveValue(`${goods.code} · Goods`);
  await dialog.locator('[data-target="rule-place"]').selectOption({ label: 'B-01' });
  await dialog.locator('[data-target="rule-position"]').fill('5');
  await dialog.locator('[data-target="rule-save"]').click();
  await expect(page.getByRole('row', { name: goods.code })).toContainText(`${wh.code}/B-01`);
  await page.getByRole('button', { name: `Delete the rule for ${goods.code}` }).click();
  await expect(page.getByText('There are no rules yet.')).toBeVisible();

  // Taking the limit away again.
  await page.goto('/app/stock/warehouses');
  await page.locator(`[data-target="location-edit-${wh.a.id}"]`).click();
  await expect(form.getByLabel('Most stock units')).toHaveValue('3');
  await form.getByLabel('Most stock units').fill('');
  await form.locator('[data-target="location-modal-submit"]').click();
  await expect(page.getByText('Saved location A-01.')).toBeVisible();
  expect((await saved()).max_quantity ?? null).toBeNull();
  errors.assertClean();
});

test('a move without an answer is sent again as it was, also after leaving the page', async ({ page, request }) => {
  const send = sender(request);
  const wh = await warehouse(send);
  const goods = await received(send, wh.dock.id, 4);
  await signInAsAdmin(page);
  await page.goto('/app/stock/put-away');
  await page.locator('[data-target="put-away-warehouse"]').selectOption(wh.id);
  await page.getByRole('button', { name: `Put away 4 pcs ${goods.code}` }).click();
  await page.locator('[data-target="put-away-place"]').selectOption({ label: 'B-01' });
  await page.locator('[data-target="put-away-quantity"]').fill('1');

  // The server books it, and the answer gets lost.
  const ids: string[] = [];
  await page.route('**/api/v1/inventory/put-away', async (route) => {
    if (route.request().method() !== 'POST') return route.fallback();
    ids.push(route.request().postDataJSON().id);
    await route.fetch();
    await route.abort();
  });
  await page.locator('[data-target="put-away-confirm"]').click();
  await expect(page.locator('[data-target="put-away-unanswered"]')).toBeVisible();
  await expect(page.locator('[data-target="put-away-confirm"]')).toBeDisabled();
  await scan(page, goods.code);
  await expect(page.locator('[data-target="scan-error"]')).toContainText('Finish this step first');
  await page.unroute('**/api/v1/inventory/put-away');

  await page.getByRole('link', { name: '← Inventory' }).click();
  await page.locator('[data-target="stock-nav-put-away"]').click();
  const again = page.waitForRequest((r) => r.method() === 'POST' && r.url().endsWith('/inventory/put-away'));
  await page.locator('[data-target="put-away-retry"]').click();
  ids.push((await again).postDataJSON().id);
  await expect(page.locator('[data-target="scan-ok"], [data-target="put-away-page"] [role="status"]').first())
    .toContainText(`1 pcs ${goods.code} put away at`);
  await expect(page.locator('[data-target="put-away-unanswered"]')).toHaveCount(0);
  expect(ids[1]).toBe(ids[0]);
  expect(await stock(send, goods.id)).toMatchObject({ DOCK: 3, 'B-01': 1 });
});

const isPutAway = /\/api\/v1\/inventory\/put-away(\?|$)/;

test('a list from before the answer to an earlier move is read again', async ({ page, request }) => {
  const send = sender(request);
  const wh = await warehouse(send);
  const goods = await received(send, wh.dock.id, 4);
  await signInAsAdmin(page);
  // The page opens on this warehouse each time.
  await page.route('**/api/v1/inventory/warehouses', async (route) => {
    const response = await route.fetch();
    const all = (await response.json()) as Id[];
    await route.fulfill({ response, json: all.filter((w) => w.id === wh.id) });
  });
  await page.goto('/app/stock/put-away');
  await page.getByRole('button', { name: `Put away 4 pcs ${goods.code}` }).click();
  await page.locator('[data-target="put-away-place"]').selectOption({ label: 'B-01' });
  await page.locator('[data-target="put-away-quantity"]').fill('1');

  // The move is on its way when the page is left. The page that opens next reads the list before the move
  // is booked, and gets it after the answer to the move.
  let listRead = () => {};
  const readFirst = new Promise<void>((resolve) => (listRead = resolve));
  const moved = page.waitForEvent('requestfinished', (r) => r.method() === 'POST' && isPutAway.test(r.url()));
  let lists = 0;
  await page.route(isPutAway, async (route) => {
    if (route.request().method() === 'POST') {
      await readFirst;
      return route.fulfill({ response: await route.fetch() });
    }
    const response = await route.fetch();
    if (++lists === 1) {
      listRead();
      await moved;
      await page.waitForTimeout(300);
    }
    await route.fulfill({ response });
  });
  await page.locator('[data-target="put-away-confirm"]').click();
  await page.getByRole('link', { name: '← Inventory' }).click();
  await page.locator('[data-target="stock-nav-put-away"]').click();

  await expect(page.getByRole('button', { name: `Put away 3 pcs ${goods.code}` })).toBeEnabled();
  await expect(page.locator('[data-target="put-away-unanswered"]')).toHaveCount(0);
  expect(lists).toBe(2);
  expect(await stock(send, goods.id)).toMatchObject({ DOCK: 3, 'B-01': 1 });
});

test('refreshing brings new places, and nothing is booked from a list that could not be refreshed', async ({
  page,
  request,
}) => {
  const send = sender(request);
  const wh = await warehouse(send);
  const goods = await received(send, wh.dock.id, 4);
  await signInAsAdmin(page);
  await page.goto('/app/stock/put-away');
  await page.locator('[data-target="put-away-warehouse"]').selectOption(wh.id);
  await page.getByRole('button', { name: `Put away 4 pcs ${goods.code}` }).click();
  await page.locator('[data-target="put-away-quantity"]').fill('2');

  await send('post', '/inventory/locations', { warehouse_id: wh.id, code: 'C-01' });
  await page.locator('[data-target="put-away-refresh"]').click();
  await page.locator('[data-target="put-away-place"]').selectOption({ label: 'C-01' });
  await expect(page.locator('[data-target="put-away-quantity"]')).toHaveValue('2');

  await page.route('**/api/v1/inventory/warehouses', (route) => route.abort());
  await page.locator('[data-target="put-away-refresh"]').click();
  await expect(page.locator('[data-target="put-away-failed"]')).toBeVisible();
  await expect(page.locator('[data-target="put-away-confirm"]')).toHaveCount(0);
  await page.unroute('**/api/v1/inventory/warehouses');
  await page.getByRole('button', { name: 'Load again' }).click();
  await page.getByRole('button', { name: `Put away 4 pcs ${goods.code}` }).click();
  await scan(page, `${wh.code}-C-01`);
  await scan(page, `${wh.code}-C-01`);
  await expect(page.locator('[data-target="scan-ok"]')).toHaveText(`4 pcs ${goods.code} put away at ${wh.code}/C-01`);
  expect(await stock(send, goods.id)).toMatchObject({ 'C-01': 4 });
});

test('receiving a purchase order proposes the only receiving location', async ({ page, request }) => {
  const send = sender(request);
  const wh = await warehouse(send);
  const supplier = await send<Id>('post', '/suppliers', { name: unique('Dock supplier'), country: 'BE' });
  const product = await send<Id>('post', '/products', { code: code('GOODS'), name: 'Goods', unit: 'pcs' });
  const order = await send<Id>('post', '/purchase-orders', {
    supplier_id: supplier.id,
    lines: [{ product_id: product.id, quantity: '5', unit_price: '12.00', vat_rate: '21' }],
  });
  await send('post', `/purchase-orders/${order.id}/approve`);
  await send('post', `/purchase-orders/${order.id}/send`);

  // Other tests make receiving locations too: show only this warehouse, with a storage place first.
  const all = await send<Array<Id & { locations: Array<{ purpose: string }> }>>('get', '/inventory/warehouses');
  const mine = all.filter((w) => w.id === wh.id);
  mine[0].locations.sort((x, y) => Number(x.purpose === 'receiving') - Number(y.purpose === 'receiving'));
  await signInAsAdmin(page);
  await page.route('**/inventory/warehouses', (route) => route.fulfill({ json: mine }));
  await page.goto(`/app/purchase-orders/${order.id}`);
  await page.locator('[data-target="po-receive"]').click();
  await expect(page.locator('[data-target="po-receive-location"]')).toHaveValue(`${wh.id}|${wh.dock.id}`);
  await page.locator('[data-target="po-receive-submit"]').click();
  await expect(page.locator('[data-target="po-detail-status"]')).toContainText('Received');
  expect(await stock(send, product.id)).toEqual({ DOCK: 5 });
});
