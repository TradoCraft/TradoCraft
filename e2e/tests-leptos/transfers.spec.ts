import { randomUUID } from 'node:crypto';
import { APIRequestContext, expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

const code = (prefix: string): string => unique(prefix).replace(' ', '-').toUpperCase();

type Id = { id: string };
type Line = Id & { quantity: string; open_quantity: string };
type Detail = { transfer: Id & { number: string; status: string; version: number }; lines: Line[] };

function sender(request: APIRequestContext) {
  return async <T>(method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> => {
    const response = await request[method](`${api}${path}`, { headers: asAdmin, data });
    expect(response.ok(), `${method} ${path}: ${await response.text()}`).toBeTruthy();
    return (response.status() === 204 ? undefined : await response.json()) as T;
  };
}
type Send = ReturnType<typeof sender>;

async function warehouse(send: Send, places: Array<[string, string]>) {
  const wh = code('TR');
  const { id } = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Transfers' });
  const at: Record<string, string> = {};
  for (const [name, purpose] of places) {
    at[name] = (await send<Id>('post', '/inventory/locations', { warehouse_id: id, code: name, purpose })).id;
  }
  return { id, code: wh, at };
}

/** One warehouse with two places to take from, and one with a dock where goods arrive. */
const two = async (send: Send) => ({
  a: await warehouse(send, [['A-1', 'storage'], ['A-2', 'storage']]),
  b: await warehouse(send, [['DOCK', 'receiving'], ['B-1', 'storage']]),
});

async function goods(send: Send, location: string, quantity: number, more: object = {}) {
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

/** A transfer that is made, and sent when asked. */
async function transfer(send: Send, from: string, to: string, lines: object[], sent: boolean, more: object = {}) {
  const made = await send<Detail>('post', '/inventory/warehouse-transfers', {
    id: randomUUID(), from_warehouse_id: from, to_warehouse_id: to, note: '', lines, ...more,
  });
  const path = `/inventory/warehouse-transfers/${made.transfer.id}`;
  return sent ? send<Detail>('post', `${path}/send`, { version: made.transfer.version }) : made;
}

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

const scan = async (page: Page, text: string): Promise<void> => {
  const field = at(page, 'scan-field');
  await field.fill(text);
  await field.press('Enter');
};

test('goods are sent to another warehouse and received there', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { a, b } = await two(send);
  const scanned = await goods(send, a.at['A-1'], 5);
  const typed = await goods(send, a.at['A-2'], 4);

  await signInAsAdmin(page);
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-transfers').click();
  await at(page, 'transfer-new').click();
  await at(page, 'transfer-from').selectOption(a.id);
  await at(page, 'transfer-to').selectOption(a.id);
  await at(page, 'transfer-create').click();
  await expect(page.getByRole('dialog').getByRole('alert')).toHaveText('Choose two different warehouses.');
  await at(page, 'transfer-to').selectOption(b.id);
  await at(page, 'transfer-expected').fill('2020-01-02');
  await at(page, 'transfer-note').fill('with the van');
  await at(page, 'transfer-create').click();

  // The draft: by scanning.
  await expect(page).toHaveURL(/\/app\/stock\/transfers\/[0-9a-f-]{36}$/);
  await expect(at(page, 'transfer-empty')).toBeVisible();
  await expect(at(page, 'transfer-status')).toHaveText('Draft');
  await expect(at(page, 'transfer-about')).toContainText('with the van');
  await expect(at(page, 'transfer-send')).toBeDisabled();
  await scan(page, scanned.code);
  await expect(at(page, 'scan-error')).toContainText('the location the goods are taken from first');
  await scan(page, `${b.code}-B-1`);
  await expect(at(page, 'scan-error')).toContainText(`is not a location of ${a.code}`);
  await scan(page, `${a.code}-A-1`);
  await expect(at(page, 'transfer-place')).toHaveValue(a.at['A-1']);
  // A fast scanner does not wait for the answer.
  await scan(page, scanned.code);
  await scan(page, scanned.code);
  await scan(page, scanned.code);
  const lines = at(page, 'transfer-lines').locator('li');
  await expect(lines).toHaveCount(1);
  await expect(lines).toContainText(`3 pcs ${scanned.code}`);

  // And by hand.
  await at(page, 'transfer-add').click();
  const dialog = page.getByRole('dialog', { name: 'Add goods' });
  await dialog.getByLabel('Product', { exact: true }).fill(typed.code);
  await dialog.getByRole('option', { name: typed.code }).click();
  await expect(at(page, 'goods-from')).toHaveValue('0');
  await expect(at(page, 'goods-from')).toContainText(`${a.code}/A-2 · 4 pcs`);
  await at(page, 'goods-quantity').fill('4');
  await at(page, 'goods-add').click();
  await expect(dialog).toHaveCount(0);
  await expect(lines).toHaveCount(2);
  await at(page, 'transfer-send').click();
  await at(page, 'transfer-confirm').click();
  await expect(at(page, 'transfer-status')).toHaveText('On its way');
  await expect(at(page, 'transfer-late')).toBeVisible();
  expect(await stock(send, scanned.id)).toEqual({ 'A-1': 2 });

  // It is on its way: listed, and part of the numbers of the product.
  const number = (await page.locator('h1').innerText()).split(' ')[0];
  await page.goto(`/app/stock/products/${scanned.id}`);
  await expect(at(page, 'product-stock-summary').locator('div', { hasText: 'On its way' }).first()).toContainText('3');
  await page.goto('/app/stock/transfers');
  const row = page.getByRole('row', { name: number });
  await expect(row).toContainText(`${a.code} → ${b.code}`);
  await expect(row).toContainText('0 / 2');
  await expect(row).toContainText('2020-01-02 (late)');

  // With a phone, at the other end.
  await page.setViewportSize({ width: 412, height: 915 });
  await row.getByRole('link', { name: number }).click();
  await expect(at(page, 'transfer-place')).toHaveValue(b.at.DOCK);
  await at(page, 'transfer-receive').click();
  await expect(at(page, 'scan-error')).toHaveText('Enter the quantity of at least one line.');
  await scan(page, scanned.code);
  await expect(at(page, 'scan-ok')).toContainText('1 pcs of 3 pcs');
  await scan(page, scanned.code);
  await expect(at(page, 'scan-ok')).toContainText('2 pcs of 3 pcs');
  await at(page, 'transfer-receive').click();
  await expect(at(page, 'scan-ok')).toHaveText('The goods are received.');
  await expect(lines.filter({ hasText: scanned.code })).toContainText('received 2 pcs · on its way 1 pcs');
  await scan(page, scanned.code);
  await scan(page, scanned.code);
  await expect(at(page, 'scan-error')).toHaveText(`Only 1 pcs of ${scanned.code} is still on its way.`);

  // One goes back, one was lost, and the rest arrived elsewhere in the warehouse.
  await at(page, 'transfer-return').click();
  await at(page, 'transfer-confirm').click();
  await expect(lines.filter({ hasText: scanned.code })).toContainText('returned 1 pcs');
  const quantity = lines.filter({ hasText: typed.code }).getByRole('textbox');
  await quantity.fill('5');
  await at(page, 'transfer-write-off').click();
  await expect(at(page, 'scan-error')).toHaveText(`Only 4 pcs of ${typed.code} is still on its way.`);
  await quantity.fill('1');
  await at(page, 'transfer-write-off').click();
  await expect(at(page, 'transfer-confirm')).toBeDisabled();
  await at(page, 'transfer-loss-note').fill('Fell off');
  await at(page, 'transfer-confirm').click();
  await expect(lines.filter({ hasText: typed.code })).toContainText('lost 1 pcs · on its way 3 pcs');
  await scan(page, `${b.code}-B-1`);
  await at(page, 'transfer-all').click();
  await expect(quantity).toHaveValue('3');
  await at(page, 'transfer-receive').click();
  await expect(at(page, 'transfer-status')).toHaveText('Done');
  await expect(at(page, 'scan')).toHaveCount(0);
  expect(await stock(send, scanned.id)).toEqual({ 'A-1': 3, DOCK: 2 });
  expect(await stock(send, typed.id)).toEqual({ 'B-1': 3 });
  errors.assertClean();
});

test('a draft shows how it is now when somebody else changed it, and can be cancelled', async ({ page, request }) => {
  const send = sender(request);
  const { a, b } = await two(send);
  const mine = await goods(send, a.at['A-1'], 5);
  const theirs = await goods(send, a.at['A-1'], 5);
  const line = (product: string) => ({ product_id: product, from_location_id: a.at['A-1'], quantity: '1' });
  const made = await transfer(send, a.id, b.id, [line(mine.id)], false);
  const path = `/inventory/warehouse-transfers/${made.transfer.id}`;
  await signInAsAdmin(page);
  await page.goto(`/app/stock/transfers/${made.transfer.id}`);
  await scan(page, `${a.code}-A-1`);
  await expect(at(page, 'scan-ok')).toBeVisible();

  await send('put', path, {
    version: made.transfer.version, from_warehouse_id: a.id, to_warehouse_id: b.id, note: 'changed',
    lines: [line(mine.id), line(theirs.id)],
  });
  await scan(page, mine.code);
  await expect(at(page, 'scan-error')).toContainText('was changed in the meantime');
  await expect(at(page, 'transfer-lines')).toContainText(theirs.code);
  await scan(page, mine.code);
  await expect(at(page, 'transfer-lines')).toContainText(`2 pcs ${mine.code}`);

  // More than there is: refused as a whole, and the draft stays.
  await at(page, 'transfer-add').click();
  const dialog = page.getByRole('dialog', { name: 'Add goods' });
  await dialog.getByLabel('Product', { exact: true }).fill(theirs.code);
  await dialog.getByRole('option', { name: theirs.code }).click();
  await at(page, 'goods-quantity').fill('8');
  await at(page, 'goods-add').click();
  await expect(at(page, 'transfer-lines')).toContainText(`9 pcs ${theirs.code}`);
  await at(page, 'transfer-send').click();
  await expect(page.getByRole('dialog')).toContainText(`The goods leave ${a.code} now.`);
  await at(page, 'transfer-confirm').click();
  await expect(at(page, 'scan-error')).toBeVisible();
  await expect(at(page, 'transfer-status')).toHaveText('Draft');
  await page.getByRole('button', { name: `Remove 9 pcs ${theirs.code}` }).click();
  await expect(at(page, 'transfer-lines').locator('li')).toHaveCount(1);
  expect(await stock(send, mine.id)).toEqual({ 'A-1': 5 });

  await at(page, 'transfer-cancel').click();
  await page.getByRole('button', { name: 'Keep it' }).click();
  await at(page, 'transfer-cancel').click();
  await at(page, 'transfer-confirm').click();
  await expect(at(page, 'transfer-status')).toHaveText('Cancelled');
  await expect(at(page, 'transfer-send')).toHaveCount(0);
  await page.getByRole('link', { name: '← Transfers' }).click();
  await expect(at(page, 'transfers-status')).toHaveValue('all');
  await expect(page.getByRole('row', { name: made.transfer.number })).toContainText('Cancelled');
});

test('serial units and lots are named', async ({ page, request }) => {
  const send = sender(request);
  const { a, b } = await two(send);
  const lots = code('LOTS');
  const { id } = await send<Id>('post', '/products', { code: lots, name: 'In lots', unit: 'pcs', tracking: 'lot' });
  for (const lot of ['L1', 'L2']) {
    await send('post', '/inventory/receipts', {
      id: randomUUID(), location_id: a.at['A-1'], product_id: id, quantity: '3', lot_number: `${lots}-${lot}`,
    });
  }
  const made = await transfer(send, a.id, b.id, [], false);
  await signInAsAdmin(page);
  await page.goto(`/app/stock/transfers/${made.transfer.id}`);
  await scan(page, `${a.code}-A-1`);
  await scan(page, lots);
  await expect(at(page, 'scan-error')).toHaveText('Scan the lot');
  await scan(page, `${lots}-L1`);
  const lines = at(page, 'transfer-lines').locator('li');
  await expect(lines).toContainText(`Lot ${lots}-L1`);
  await at(page, 'transfer-add').click();
  const dialog = page.getByRole('dialog', { name: 'Add goods' });
  await dialog.getByLabel('Product', { exact: true }).fill(lots);
  await dialog.getByRole('option', { name: lots }).click();
  await at(page, 'goods-quantity').fill('2');
  await at(page, 'goods-add').click();
  await expect(dialog.getByRole('alert')).toHaveText('Choose where the goods are taken from.');
  await at(page, 'goods-from').selectOption({ label: `${a.code}/A-1 · Lot ${lots}-L2 · 3 pcs` });
  await at(page, 'goods-add').click();
  await expect(lines).toHaveCount(2);
  await at(page, 'transfer-send').click();
  await at(page, 'transfer-confirm').click();
  await expect(at(page, 'transfer-status')).toHaveText('On its way');
  await scan(page, lots);
  await expect(at(page, 'scan-error')).toHaveText('Scan the lot');
  await scan(page, `${lots}-L2`);
  await expect(at(page, 'scan-ok')).toContainText('1 pcs of 2 pcs');
});

test('a receipt without an answer is sent again as it was, also after leaving the page', async ({ page, request }) => {
  const send = sender(request);
  const { a, b } = await two(send);
  const product = await goods(send, a.at['A-1'], 5);
  const line = { product_id: product.id, from_location_id: a.at['A-1'], quantity: '5' };
  const sent = await transfer(send, a.id, b.id, [line], true);
  await signInAsAdmin(page);
  await page.goto(`/app/stock/transfers/${sent.transfer.id}`);
  const quantity = at(page, `transfer-quantity-${sent.lines[0].id}`);
  await quantity.fill('2');

  // The server books it, and the answer gets lost.
  const ids: string[] = [];
  await page.route('**/receive', async (route) => {
    ids.push(route.request().postDataJSON().entries[0].id);
    await route.fetch();
    await route.abort();
  });
  await at(page, 'transfer-receive').click();
  await expect(at(page, 'transfer-unanswered')).toBeVisible();
  await expect(at(page, 'transfer-receive')).toBeDisabled();
  await expect(quantity).toBeDisabled();
  await scan(page, product.code);
  await expect(at(page, 'scan-error')).toContainText('Finish this step first');
  await page.unroute('**/receive');

  await page.getByRole('link', { name: '← Transfers' }).click();
  await page.getByRole('link', { name: sent.transfer.number }).click();
  await expect(at(page, 'transfer-unanswered')).toBeVisible();
  const again = page.waitForRequest((r) => r.url().endsWith('/receive'));
  await at(page, 'transfer-retry').click();
  ids.push((await again).postDataJSON().entries[0].id);
  await expect(at(page, 'scan-ok')).toHaveText('The goods are received.');
  await expect(at(page, 'transfer-unanswered')).toHaveCount(0);
  await expect(at(page, 'transfer-lines')).toContainText('received 2 pcs · on its way 3 pcs');
  expect(ids[1]).toBe(ids[0]);
  expect(await stock(send, product.id)).toEqual({ DOCK: 2 });

  // Somebody else received the rest: a clear refusal shows what there is now.
  await quantity.fill('3');
  await send('post', `/inventory/warehouse-transfers/${sent.transfer.id}/receive`, {
    entries: [{ id: randomUUID(), line_id: sent.lines[0].id, quantity: '3', location_id: b.at['B-1'] }],
  });
  await at(page, 'transfer-receive').click();
  await expect(at(page, 'transfer-status')).toHaveText('Done');
  await expect(at(page, 'scan-error')).toContainText('nothing of');
  expect(await stock(send, product.id)).toEqual({ DOCK: 2, 'B-1': 3 });
});

test('a loss cannot be confirmed while the page is busy, and is not forgotten', async ({ page, request }) => {
  const send = sender(request);
  const { a, b } = await two(send);
  const product = await goods(send, a.at['A-1'], 10);
  const line = { product_id: product.id, from_location_id: a.at['A-1'], quantity: '5' };
  const first = await transfer(send, a.id, b.id, [line], true);
  const second = await transfer(send, a.id, b.id, [line], true);
  await signInAsAdmin(page);
  await page.goto(`/app/stock/transfers/${first.transfer.id}`);

  // The answer to a receipt on the first transfer comes while a loss on the second is written down.
  let answer = () => {};
  const answered = new Promise<void>((resolve) => (answer = resolve));
  await page.route('**/receive', async (route) => {
    await answered;
    await route.continue();
  });
  await at(page, `transfer-quantity-${first.lines[0].id}`).fill('5');
  await at(page, 'transfer-receive').click();
  await page.getByRole('link', { name: '← Transfers' }).click();
  await page.getByRole('link', { name: second.transfer.number }).click();
  await at(page, `transfer-quantity-${second.lines[0].id}`).fill('1');
  await at(page, 'transfer-write-off').click();
  await at(page, 'transfer-loss-note').fill('Fell off');
  await expect(at(page, 'transfer-confirm')).toBeEnabled();

  // That answer makes the page read the transfer again.
  let read = () => {};
  const mayRead = new Promise<void>((resolve) => (read = resolve));
  const detail = `**/warehouse-transfers/${second.transfer.id}`;
  await page.route(detail, async (route) => {
    await mayRead;
    await route.continue();
  });
  const reading = page.waitForRequest(detail);
  answer();
  await reading;
  await expect(at(page, 'transfer-confirm')).toBeDisabled();
  read();
  await expect(at(page, 'transfer-loss-note')).toHaveValue('Fell off');
  await at(page, 'transfer-confirm').click();
  await expect(at(page, 'transfer-lines')).toContainText('lost 1 pcs · on its way 4 pcs');
});
