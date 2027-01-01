import { randomUUID } from 'node:crypto';
import { APIRequestContext, expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

const code = (prefix: string): string => unique(prefix).replace(' ', '-').toUpperCase();

type Id = { id: string };
type Moved = { lot_id: string; serial_unit_id: string };

function sender(request: APIRequestContext) {
  return async <T>(method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> => {
    const response = await request[method](`${api}${path}`, { headers: asAdmin, data });
    expect(response.ok(), `${method} ${path}: ${await response.text()}`).toBeTruthy();
    return (response.status() === 204 ? undefined : await response.json()) as T;
  };
}
type Send = ReturnType<typeof sender>;

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

/** From the trace of `lot` to the list, which still shows all lots with `search`. */
async function backToList(page: Page, lot: string, search: string) {
  await page.getByRole('link', { name: `← Lot ${lot}` }).click();
  await page.getByRole('link', { name: '← Lots' }).click();
  await expect(at(page, 'lots-in-stock')).not.toBeChecked();
  await expect(at(page, 'lots-search')).toHaveValue(search);
}

async function goods(send: Send) {
  const wh = await send<Id>('post', '/inventory/warehouses', { code: code('TRWH'), name: 'Trace' });
  const shelf = await send<Id>('post', '/inventory/locations', { warehouse_id: wh.id, code: 'S-01' });
  const product = async (prefix: string, tracking: string, manufactured = false) => {
    const sku = code(prefix);
    const { id } = await send<Id>('post', '/products', {
      code: sku, name: `Name ${prefix}`, unit: 'pcs', tracking, product_type: manufactured ? 'manufactured' : 'purchased',
    });
    return { id, sku };
  };
  const receive = (productId: string, quantity: string, lot: string) =>
    send<Moved>('post', '/inventory/receipts', {
      id: randomUUID(), location_id: shelf.id, product_id: productId, quantity, unit_cost: '2', lot_number: lot,
    });
  const issue = (body: object) =>
    send('post', '/inventory/issues', { id: randomUUID(), location_id: shelf.id, ...body });
  /** One `made` out of two `part`s. */
  const build = async (made: string, part: string, output: object): Promise<string> => {
    const bom = await send<Id>('post', `/products/${made}/boms`, {});
    await send('put', `/boms/${bom.id}`, { lines: [{ component_product_id: part, quantity: '2' }] });
    await send('post', `/boms/${bom.id}/activate`);
    const order = await send<Id>('post', '/production-orders', { product_id: made, quantity: '1' });
    await send('post', `/production-orders/${order.id}/complete`, {
      output: { quantity: '1', location_id: shelf.id, ...output },
    });
    return order.id;
  };
  return { product, receive, issue, build };
}

test('a lot is traced to the unit it went into and the customer who has it', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { product, receive, issue, build } = await goods(send);
  const bolt = await product('BOLT', 'lot');
  const pump = await product('PUMP', 'serial', true);
  const lot = code('TRLOT');
  const serial = code('TRSN');
  const { lot_id } = await receive(bolt.id, '2', lot);
  const order = await build(pump.id, bolt.id, { serial_numbers: [serial] });
  const units = await send<{ items: Id[] }>('get', `/serials?q=${serial}`);
  const unit = units.items[0].id;
  const name = code('TRCUST');
  const [zone] = await send<Id[]>('get', '/price-zones');
  const customer = await send<Id>('post', '/customers', { code: name, name, price_zone_id: zone.id });
  await issue({ product_id: pump.id, quantity: '1', serial_unit_id: unit, reason: 'shipment', customer_id: customer.id });

  // The lot is used up: only the list with all lots has it, also after coming back.
  await signInAsAdmin(page);
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-lots').click();
  await at(page, 'lots-in-stock').uncheck();
  await at(page, 'lots-search').fill(lot);
  await page.getByRole('link', { name: lot }).click();
  await at(page, 'lot-trace').click();
  await expect(page).toHaveURL(new RegExp(`/stock/lots/${lot_id}/trace`));

  await expect(page.getByRole('heading', { level: 1 })).toContainText(`${bolt.sku} · Lot ${lot}`);
  await expect(at(page, 'trace-warning')).toHaveCount(0);
  await expect(at(page, 'trace-customers').getByRole('link')).toHaveText([name]);
  const moves = at(page, 'trace-moves').locator('tbody tr');
  await expect(moves).toHaveCount(2);
  await expect(moves.first()).toContainText('In');
  await expect(moves.last()).toContainText('Consumption');
  await expect(moves.last().getByRole('link')).toHaveAttribute('href', `/app/production/${order}`);
  const use = at(page, 'trace-uses').locator('[data-target="trace-item"]');
  await expect(use).toHaveCount(1);
  await expect(use).toContainText('Delivered');
  await expect(use).toContainText(`Made with ${bolt.sku} · Lot ${lot} · 2 pcs · Production order`);
  await expect(use).toContainText('Shipment');
  await expect(use.getByRole('link', { name })).toHaveAttribute('href', `/app/customers/${customer.id}`);

  await backToList(page, lot, lot);
  await page.getByRole('link', { name: lot }).click();
  await at(page, 'lot-trace').click();

  // And backwards from the unit.
  await use.getByRole('link', { name: serial }).click();
  await expect(page).toHaveURL(new RegExp(`/stock/serials/${unit}/trace\\?`));
  await expect(page.getByRole('heading', { level: 1 })).toContainText(`${pump.sku} · Serial number ${serial}`);
  await expect(at(page, 'trace-customers').getByRole('link')).toHaveText([name]);
  await expect(at(page, 'trace-uses')).toContainText('It was not used in anything.');
  const source = at(page, 'trace-sources').locator('[data-target="trace-item"]');
  await expect(source).toContainText(`Used for ${pump.sku} · Serial number ${serial} · 2 pcs`);
  await source.getByRole('link', { name: lot }).click();
  await expect(page.getByRole('heading', { level: 1 })).toContainText(`Lot ${lot}`);
  await backToList(page, lot, lot);
  errors.assertClean();
});

test('a trace leads to that of another lot, and back to the list as it was', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { product, receive, build } = await goods(send);
  const bolt = await product('BOLT', 'lot');
  const plate = await product('PLATE', 'lot', true);
  const [lot, made] = [code('TRLOT'), code('TRMADE')];
  await receive(bolt.id, '2', lot);
  await build(plate.id, bolt.id, { lot_number: made });
  await signInAsAdmin(page);
  await page.goto(`/app/stock/lots?q=${lot}&all=1`);
  await page.getByRole('link', { name: lot }).click();
  await at(page, 'lot-trace').click();
  const title = page.getByRole('heading', { level: 1 });
  await expect(title).toContainText(`${bolt.sku} · Lot ${lot}`);

  // The same page, now of the other lot.
  await at(page, 'trace-uses').getByRole('link', { name: made }).click();
  await expect(title).toContainText(`${plate.sku} · Lot ${made}`);
  await expect(at(page, 'trace-sources')).toContainText(`Used for ${plate.sku} · Lot ${made} · 2 pcs`);
  await backToList(page, made, lot);
  errors.assertClean();
});

test('a trace says when customers may be missing', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { product, receive, issue, build } = await goods(send);
  const bolt = await product('BOLT', 'lot');
  const frame = await product('FRAME', 'none', true);
  const lot = code('TRLOT');
  const { lot_id } = await receive(bolt.id, '10', lot);
  await signInAsAdmin(page);
  await page.goto(`/app/stock/lots/${lot_id}/trace`);
  await expect(at(page, 'trace-customers')).toContainText('No customer received it.');
  await expect(at(page, 'trace-warning')).toHaveCount(0);

  await build(frame.id, bolt.id, {});
  await issue({ product_id: bolt.id, quantity: '1', lot_id, reason: 'shipment' });
  await page.reload();
  await expect(at(page, 'trace-warning')).toHaveText([
    /products without lots or serial numbers/,
    /It went out once without a customer being named/,
  ]);
  await expect(at(page, 'trace-customers')).not.toContainText('No customer received it.');
  await expect(at(page, 'trace-uses')).toContainText('cannot be followed further');
  // Opened directly, the page leads to the lot, and the lot to the list.
  await page.getByRole('link', { name: `← Lot ${lot}` }).click();
  await expect(at(page, 'lot-status')).toHaveText('Available');
  await page.getByRole('link', { name: '← Lots' }).click();
  await expect(page).toHaveURL(/\/app\/stock\/lots$/);
  errors.assertClean();
});

test('a serial number leads to its trace', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { product } = await goods(send);
  const pump = await product('PUMP', 'serial');
  const serial = code('TRSN');
  const made = await send<{ unit: Id }>('post', `/products/${pump.id}/serials`, { serial_number: serial });
  await signInAsAdmin(page);
  await page.goto(`/app/products/${pump.id}`);
  await page.getByRole('button', { name: /serials/i }).or(page.getByRole('tab', { name: /serials/i })).first().click();
  await page.getByRole('button', { name: serial }).click();
  await page.getByRole('link', { name: 'Trace' }).click();
  await expect(page).toHaveURL(new RegExp(`/stock/serials/${made.unit.id}/trace$`));
  await expect(at(page, 'trace-moves')).toContainText('Nothing came in or went out.');
  await page.getByRole('link', { name: `← ${pump.sku}` }).click();
  await expect(page).toHaveURL(new RegExp(`/products/${pump.id}$`));
  errors.assertClean();
});
