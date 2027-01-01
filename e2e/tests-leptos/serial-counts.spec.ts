import { randomUUID } from 'node:crypto';
import { APIRequestContext, expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

const code = (prefix: string): string => unique(prefix).replace(' ', '-').toUpperCase();

type Id = { id: string };
type Detail = { count: Id };

function sender(request: APIRequestContext) {
  return async <T>(method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> => {
    const response = await request[method](`${api}${path}`, { headers: asAdmin, data });
    expect(response.ok(), `${method} ${path}: ${await response.text()}`).toBeTruthy();
    return (response.status() === 204 ? undefined : await response.json()) as T;
  };
}
type Send = ReturnType<typeof sender>;

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

/** A warehouse with two shelves, and a way to put units there. */
async function shelves(send: Send) {
  const warehouse = code('SCWH');
  const wh = await send<Id>('post', '/inventory/warehouses', { code: warehouse, name: 'Serial count' });
  const shelf = async (name: string) => {
    const barcode = code(`SC${name}`);
    const { id } = await send<Id>('post', '/inventory/locations', { warehouse_id: wh.id, code: name, barcode });
    return { id, barcode, label: `${warehouse}/${name}` };
  };
  const product = async (prefix: string) => {
    const sku = code(prefix);
    const { id } = await send<Id>('post', '/products', {
      code: sku, name: `Name ${prefix}`, unit: 'pcs', tracking: 'serial', product_type: 'purchased',
    });
    return { id, sku };
  };
  const receive = async (product_id: string, location_id: string, serial_number: string) => {
    const move = await send<{ serial_unit_id: string }>('post', '/inventory/receipts', {
      id: randomUUID(), location_id, product_id, quantity: '1', unit_cost: '2', serial_number,
    });
    return move.serial_unit_id;
  };
  return { here: await shelf('A-01'), there: await shelf('B-01'), product, receive };
}

async function scan(page: Page, text: string) {
  await at(page, 'scan-field').fill(text);
  await at(page, 'scan-field').press('Enter');
}

const group = (page: Page, name: string) => at(page, `serial-group-${name}`).locator('[data-target="serial-unit"]');

test('units are scanned, decided about and posted', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { here, there, product, receive } = await shelves(send);
  const pump = await product('SCPUMP');
  const [found, gone, moved, kept, stray] = ['FND', 'GON', 'MOV', 'KEP', 'STR'].map((s) => code(`SC${s}`));
  await receive(pump.id, here.id, found);
  const goneId = await receive(pump.id, here.id, gone);
  await receive(pump.id, here.id, moved);
  await receive(pump.id, here.id, kept);
  await receive(pump.id, there.id, stray);

  await signInAsAdmin(page);
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-counts').click();
  await at(page, 'counts-serial').click();
  await at(page, 'serial-count-new').click();
  await at(page, 'serial-count-start').click();
  await expect(page.getByRole('dialog').getByRole('alert')).toHaveText('Choose a location.');
  await at(page, 'serial-count-location').selectOption({ label: here.label });
  await at(page, 'serial-count-note').fill('Yearly');
  await at(page, 'serial-count-start').click();
  await expect(page).toHaveURL(/\/app\/stock\/serial-counts\/[0-9a-f-]{36}$/);
  await expect(at(page, 'serial-count-status')).toHaveText('Counting');
  await expect(at(page, 'serial-count-about')).toContainText('Yearly');
  await expect(group(page, 'missing')).toHaveCount(4);

  await scan(page, here.barcode);
  await expect(at(page, 'scan-ok')).toHaveText(`Scanning at ${here.label}.`);
  await scan(page, there.barcode);
  await expect(at(page, 'scan-error')).toContainText(`The count is for ${here.label}.`);
  await scan(page, 'NO-SUCH-UNIT');
  await expect(at(page, 'scan-error')).toBeVisible();
  // Faster than the server answers.
  await scan(page, found);
  await scan(page, stray);
  await expect(at(page, 'scan-ok')).toHaveText(`${stray} · ${pump.sku}`);
  // What is on the label that TradoCraft prints.
  await scan(page, `(240)${pump.sku}(21)${found}`);
  await expect(at(page, 'scan-ok')).toHaveText(`${found} was already scanned.`);
  await expect(group(page, 'here')).toContainText(found);
  await expect(group(page, 'elsewhere')).toContainText(`At ${there.label} according to the system`);
  await expect(group(page, 'missing')).toHaveCount(3);

  // Everything at once, and then what is different.
  await at(page, 'serial-decide-all').selectOption('scrap');
  await expect(page.getByLabel(`What to do with ${gone}`)).toHaveValue('scrap');
  await page.getByLabel(`What to do with ${kept}`).selectOption('keep');
  await page.getByLabel(`What to do with ${moved}`).selectOption('move');
  await at(page, 'serial-count-post').click();
  await expect(at(page, 'scan-error')).toHaveText(`Choose where ${moved} is.`);
  await page.getByLabel(`What to do with ${moved}`).selectOption('keep');
  await expect(at(page, 'scan-error')).toHaveCount(0);
  await page.getByLabel(`What to do with ${moved}`).selectOption('move');
  await at(page, 'serial-count-post').click();
  await expect(at(page, 'scan-error')).toBeVisible();
  await page.getByLabel(`Where ${moved} is`).selectOption({ label: there.label });
  await expect(at(page, 'scan-error')).toHaveCount(0);
  await at(page, 'serial-count-post').click();
  await expect(page.getByRole('dialog')).toContainText(
    'Found and booked at this location: 1. Missing: 1 written off, 1 moved, 1 left as they are.',
  );
  await at(page, 'serial-count-confirm').click();
  await expect(at(page, 'serial-count-status')).toHaveText('Posted');
  await expect(at(page, 'scan-field')).toHaveCount(0);
  await expect(at(page, 'scan-ok')).toHaveText('The count is posted.');
  const missing = group(page, 'missing');
  await expect(missing.filter({ hasText: gone })).toContainText('Written off');
  await expect(missing.filter({ hasText: moved })).toContainText(`Moved to ${there.label}`);
  await expect(missing.filter({ hasText: kept })).toContainText('Left as it is');
  const units = await send<{ items: { id: string; status: string }[] }>('get', `/serials?q=${gone}`);
  expect(units.items.find((u) => u.id === goneId)?.status).toBe('scrapped');

  // The way back keeps what the list shows.
  await page.getByRole('link', { name: '← Serial number counts' }).click();
  await at(page, 'serial-counts-search').fill(here.label);
  await at(page, 'serial-counts-status').selectOption('posted');
  const listed = at(page, 'serial-counts-page').locator('tbody tr');
  await expect(listed).toHaveCount(1);
  await expect(listed).toContainText('2 of 4');
  await listed.getByRole('link').click();
  await page.getByRole('link', { name: '← Serial number counts' }).click();
  await expect(at(page, 'serial-counts-status')).toHaveValue('posted');
  await expect(at(page, 'serial-counts-search')).toHaveValue(here.label);

  // Also from a count that is started there.
  await at(page, 'serial-count-new').click();
  await at(page, 'serial-count-location').selectOption({ label: there.label });
  await at(page, 'serial-count-product-input').fill(pump.sku);
  await page.getByRole('option', { name: pump.sku }).click();
  await at(page, 'serial-count-start').click();
  await expect(at(page, 'serial-count-about')).toContainText(pump.sku);
  await page.getByRole('link', { name: '← Serial number counts' }).click();
  await expect(at(page, 'serial-counts-status')).toHaveValue('posted');
  errors.assertClean();
});

test('who may not post counts blind, and can take a scan back', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { here, product, receive } = await shelves(send);
  const pump = await product('SCPUMP');
  const serial = code('SCSN');
  await receive(pump.id, here.id, serial);
  await receive(pump.id, here.id, code('SCHID'));
  const { count } = await send<Detail>('post', '/inventory/serial-counts', { location_id: here.id, note: '' });
  const email = `${code('sc-user').toLowerCase()}@example.test`;
  await send('post', '/admin/users', { email, display_name: 'Counter', roles: ['production'], disabled_modules: [] });
  await page.goto('/app/login');
  await at(page, 'login-dev-user').fill(email);
  await at(page, 'login-submit').click();
  await expect(at(page, 'active-user')).toBeVisible();

  await page.goto(`/app/stock/serial-counts/${count.id}`);
  await expect(at(page, 'serial-count-blind')).toBeVisible();
  await expect(at(page, 'serial-count-about')).not.toContainText('Expected');
  await expect(at(page, 'serial-count-empty')).toHaveText('Nothing was scanned yet.');
  await expect(at(page, 'serial-count-post')).toHaveCount(0);
  await scan(page, serial);
  await expect(group(page, 'here')).toHaveCount(1);
  await page.getByRole('button', { name: `Take back the scan of ${serial}` }).click();
  await expect(at(page, 'scan-ok')).toHaveText(`The scan of ${serial} was taken back.`);
  await expect(group(page, 'here')).toHaveCount(0);
  await scan(page, serial);
  await expect(group(page, 'here')).toHaveCount(1);

  await at(page, 'serial-count-cancel').click();
  await expect(page.getByRole('dialog')).toContainText('without changing any stock');
  await at(page, 'serial-count-confirm').click();
  await expect(at(page, 'serial-count-status')).toHaveText('Cancelled');
  await expect(group(page, 'here').getByRole('button')).toHaveCount(0);
  errors.assertClean();
});

test('a serial number of two products asks which one it is', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { here, product, receive } = await shelves(send);
  const [pump, motor] = [await product('SCPUMP'), await product('SCMOTOR')];
  const serial = code('SCSAME');
  await receive(pump.id, here.id, serial);
  await receive(motor.id, here.id, serial);
  const { count } = await send<Detail>('post', '/inventory/serial-counts', { location_id: here.id, note: '' });
  await signInAsAdmin(page);
  await page.goto(`/app/stock/serial-counts/${count.id}`);
  await scan(page, serial);
  await at(page, 'serial-which').getByRole('button', { name: motor.sku }).click();
  await expect(group(page, 'here')).toHaveCount(1);
  await expect(group(page, 'here')).toContainText(motor.sku);
  await expect(group(page, 'missing')).toContainText(pump.sku);
  errors.assertClean();
});

test('a count that changed meanwhile is not posted, and shows what is new', async ({ page, request }) => {
  const send = sender(request);
  const { here, product, receive } = await shelves(send);
  const pump = await product('SCPUMP');
  const serial = code('SCSN');
  const unit = await receive(pump.id, here.id, serial);
  const { count } = await send<Detail>('post', '/inventory/serial-counts', { location_id: here.id, note: '' });
  await signInAsAdmin(page);
  await page.goto(`/app/stock/serial-counts/${count.id}`);
  await page.getByLabel(`What to do with ${serial}`).selectOption('scrap');
  await at(page, 'serial-count-post').click();
  // A colleague finds it.
  await send('post', `/inventory/serial-counts/${count.id}/units`, { serial_unit_id: unit });
  await at(page, 'serial-count-confirm').click();
  await expect(at(page, 'scan-error')).toContainText('the count changed meanwhile');
  await expect(at(page, 'serial-count-status')).toHaveText('Counting');
  await expect(group(page, 'here')).toContainText(serial);
  await expect(group(page, 'missing')).toHaveCount(0);
});
