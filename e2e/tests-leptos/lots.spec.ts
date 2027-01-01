import { randomUUID } from 'node:crypto';
import { APIRequestContext, expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

const code = (prefix: string): string => unique(prefix).replace(' ', '-').toUpperCase();

type Id = { id: string };
type Lot = Id & { lot_number: string; status: string };

function sender(request: APIRequestContext) {
  return async <T>(method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> => {
    const response = await request[method](`${api}${path}`, { headers: asAdmin, data });
    expect(response.ok(), `${method} ${path}: ${await response.text()}`).toBeTruthy();
    return (response.status() === 204 ? undefined : await response.json()) as T;
  };
}
type Send = ReturnType<typeof sender>;

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

/** A warehouse with one place, and a product with lots. */
async function goods(send: Send) {
  const wh = await send<Id>('post', '/inventory/warehouses', { code: code('LOTWH'), name: 'Lots' });
  const shelf = await send<Id>('post', '/inventory/locations', { warehouse_id: wh.id, code: 'S-01' });
  const sku = code('GLUE');
  const product = await send<Id>('post', '/products', { code: sku, name: 'Glue', unit: 'pcs', tracking: 'lot' });
  const receive = async (lot: string): Promise<Lot> => {
    await send('post', '/inventory/receipts', {
      id: randomUUID(), location_id: shelf.id, product_id: product.id, quantity: '10', unit_cost: '2', lot_number: lot,
    });
    const lots = await send<Lot[]>('get', `/inventory/lots?product_id=${product.id}`);
    return lots.find((l) => l.lot_number === lot)!;
  };
  return { product: product.id, sku, receive };
}

async function signInAs(page: Page, send: Send, role: string): Promise<void> {
  const email = `${code('lot-user').toLowerCase()}@example.test`;
  await send('post', '/admin/users', { email, display_name: 'Lot user', roles: [role], disabled_modules: [] });
  await page.goto('/app/login');
  await at(page, 'login-dev-user').fill(email);
  await at(page, 'login-submit').click();
  await expect(at(page, 'active-user')).toBeVisible();
}

async function openLots(page: Page): Promise<void> {
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-lots').click();
  await expect(page).toHaveURL(/\/app\/stock\/lots$/);
}

async function openLot(page: Page, lot: Lot): Promise<void> {
  await openLots(page);
  await at(page, 'lots-search').fill(lot.lot_number);
  await page.getByRole('link', { name: lot.lot_number }).click();
  await expect(page).toHaveURL(new RegExp(`/stock/lots/${lot.id}`));
}

test('a lot is put in quarantine, blocked and released, each with a reason', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { receive, product, sku } = await goods(send);
  const lot = await receive(code('LOTA'));
  const other = await receive(code('LOTB'));
  await signInAsAdmin(page);
  await openLot(page, lot);
  await expect(at(page, 'lot-status')).toHaveText('Available');
  await expect(at(page, 'lot-places').getByRole('row', { name: 'S-01' })).toContainText('10 pcs');
  await expect(at(page, 'lot-history')).toHaveCount(0);

  await at(page, 'lot-to-quarantine').click();
  await at(page, 'lot-confirm').click();
  await expect(page.getByRole('dialog').getByRole('alert')).toHaveText('Give a reason.');
  await at(page, 'lot-reason').fill('Smells wrong');
  await at(page, 'lot-reason').press('Enter');
  await expect(at(page, 'lot-status')).toHaveText('In quarantine');
  await expect(at(page, 'lot-facts')).toContainText('Smells wrong');
  await at(page, 'lot-to-blocked').click();
  await expect(at(page, 'lot-reason')).toHaveValue('');
  await at(page, 'lot-reason').fill('Rejected by the lab');
  await at(page, 'lot-confirm').click();
  await expect(at(page, 'lot-status')).toHaveText('Blocked');

  // The list finds it by its status, and is still that way after coming back from the lot.
  await page.getByRole('link', { name: '← Lots' }).click();
  await at(page, 'lots-search').fill(sku);
  await expect(page.getByRole('link', { name: other.lot_number })).toBeVisible();
  await at(page, 'lots-status').selectOption('blocked');
  await expect(page.getByRole('link', { name: other.lot_number })).toHaveCount(0);
  await expect(page.getByRole('row', { name: lot.lot_number })).toContainText('Rejected by the lab');
  await page.getByRole('link', { name: lot.lot_number }).click();
  await page.goBack();
  await expect(at(page, 'lots-status')).toHaveValue('blocked');
  await expect(at(page, 'lots-search')).toHaveValue(sku);
  await expect(page.getByRole('link', { name: other.lot_number })).toHaveCount(0);
  // Also with characters that mean something in an address.
  await at(page, 'lots-search').fill('5% a&b');
  await at(page, 'lots-search').press('Enter');
  await expect(page.getByText('No lots match.')).toBeVisible();
  await expect(page).toHaveURL(/q=5%25%20a%26b&status=blocked$/);
  await at(page, 'lots-search').fill(sku);
  await page.getByRole('link', { name: lot.lot_number }).click();

  await at(page, 'lot-to-available').click();
  await at(page, 'lot-confirm').click();
  await expect(at(page, 'lot-status')).toHaveText('Available');
  const history = at(page, 'lot-history').locator('tbody tr');
  await expect(history).toHaveCount(3);
  await expect(history.first()).toContainText('Available');
  await expect(history.last()).toContainText('Smells wrong');

  await at(page, 'lot-edit').click();
  await at(page, 'lot-expiry-input').fill('2031-05-06');
  await at(page, 'lot-modal-submit').click();
  await expect(at(page, 'lot-facts')).toContainText('2031-05-06');

  // The product leads to its lots.
  await page.getByRole('link', { name: sku }).click();
  await expect(page).toHaveURL(new RegExp(`/stock/products/${product}`));
  await page.getByRole('link', { name: other.lot_number }).first().click();
  await expect(page).toHaveURL(new RegExp(`/stock/lots/${other.id}`));
  errors.assertClean();
});

test('a lot somebody else decided about meanwhile is not released', async ({ page, request }) => {
  const send = sender(request);
  const { receive } = await goods(send);
  const lot = await receive(code('LOTC'));
  await send('put', `/inventory/lots/${lot.id}/status`, { from: 'available', to: 'quarantine', reason: 'Check' });
  await signInAsAdmin(page);
  await openLot(page, lot);
  await at(page, 'lot-to-available').click();
  await send('put', `/inventory/lots/${lot.id}/status`, { from: 'quarantine', to: 'blocked', reason: 'Bad batch' });
  await at(page, 'lot-confirm').click();
  await expect(at(page, 'lot-page').getByRole('alert')).toContainText('changed meanwhile');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(at(page, 'lot-status')).toHaveText('Blocked');
  await expect(at(page, 'lot-facts')).toContainText('Bad batch');
});

test('new lots of a product and from a supplier start in quarantine', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { receive, sku } = await goods(send);
  const supplier = code('QSUP');
  await send('post', '/suppliers', { code: supplier, name: `Supplier ${supplier}`, country: 'BE' });
  await signInAsAdmin(page);
  await openLots(page);
  await at(page, 'lot-rules').click();
  await at(page, 'lot-rule-product-input').fill(sku);
  await page.getByRole('option', { name: sku }).click();
  const row = page.getByRole('row', { name: sku });
  await expect(row).toContainText('Product');
  await expect(at(page, 'lot-rule-product-input')).toHaveValue('');
  await at(page, 'lot-rule-supplier-input').fill(supplier);
  await page.getByRole('option', { name: supplier }).click();
  const bought = page.getByRole('row', { name: `Supplier ${supplier}`, country: 'BE' });
  await expect(bought).toBeVisible();

  const lot = await receive(code('LOTD'));
  expect(lot.status).toBe('quarantine');
  await row.getByRole('button', { name: 'Delete' }).click();
  await expect(row).toHaveCount(0);
  await bought.getByRole('button', { name: 'Delete' }).click();
  await expect(bought).toHaveCount(0);

  await page.getByRole('link', { name: '← Lots' }).click();
  await at(page, 'lots-search').fill(lot.lot_number);
  await page.getByRole('link', { name: lot.lot_number }).click();
  await expect(at(page, 'lot-history')).toContainText('Arrived in quarantine');
  errors.assertClean();
});

test('who may only read the stock sees the lot, and decides nothing', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { receive } = await goods(send);
  const lot = await receive(code('LOTE'));
  await signInAs(page, send, 'sales');
  await openLot(page, lot);
  await expect(at(page, 'lot-status')).toHaveText('Available');
  await expect(page.locator('[data-target^="lot-to-"]')).toHaveCount(0);
  await expect(at(page, 'lot-edit')).toHaveCount(0);
  await page.getByRole('link', { name: '← Lots' }).click();
  await at(page, 'lot-rules').click();
  await expect(at(page, 'lot-rules-page')).toBeVisible();
  await expect(at(page, 'lot-rule-product')).toHaveCount(0);
  errors.assertClean();
});
