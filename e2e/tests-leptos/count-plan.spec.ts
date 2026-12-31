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

async function warehouse(send: Send, prefix: string) {
  const wh = code(prefix);
  const { id } = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Counting' });
  const shelf = await send<Id>('post', '/inventory/locations', { warehouse_id: id, code: 'S-01' });
  return { id, code: wh, shelf: shelf.id };
}

/** A product of which ten came in, and some went out again. */
async function product(send: Send, shelf: string, prefix: string, used: number, cost?: string) {
  const sku = code(prefix);
  const { id } = await send<Id>('post', '/products', { code: sku, name: 'Goods', unit: 'pcs' });
  await send('post', '/inventory/receipts', {
    id: randomUUID(), location_id: shelf, product_id: id, quantity: '10', unit_cost: cost,
  });
  if (used > 0) {
    await send('post', '/inventory/issues', {
      id: randomUUID(), location_id: shelf, product_id: id, quantity: `${used}`,
    });
  }
  return { id, code: sku };
}

const usual = { period_months: 12, a_share: '80', b_share: '95', a_days: 30, b_days: 90, c_days: 365 };

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

const openPlan = async (page: Page, warehouse: string): Promise<void> => {
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-counts').click();
  await at(page, 'counts-plan').click();
  await at(page, 'plan-warehouse').selectOption(warehouse);
};

test('a plan is set, a count is made of it, and a class is chosen by hand', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  // With one warehouse there is nothing to choose.
  await warehouse(send, 'CPX');
  const wh = await warehouse(send, 'CPW');
  const much = await product(send, wh.shelf, 'MUCH', 8, '100');
  const some = await product(send, wh.shelf, 'SOME', 2, '90');
  const little = await product(send, wh.shelf, 'LITTLE', 2, '10');
  const unknown = await product(send, wh.shelf, 'UNKNOWN', 3);

  await signInAsAdmin(page);
  await openPlan(page, wh.id);
  await expect(at(page, 'plan-none')).toHaveText('No counts are planned for this warehouse yet.');
  await expect(at(page, 'plan-now')).toHaveCount(0);

  // The settings start with the usual ones.
  await at(page, 'plan-settings').click();
  const dialog = page.getByRole('dialog', { name: 'Planned counts' });
  await expect(dialog.getByLabel('Make a count every working day')).toBeChecked();
  await expect(dialog.getByLabel('Class A up to % of the value')).toHaveValue('80');
  await dialog.getByLabel('Make a count every working day').uncheck();
  await dialog.getByLabel('Class A up to % of the value').fill('96');
  await at(page, 'plan-save').click();
  await expect(dialog.getByRole('alert')).toContainText('class A is lower than class B');
  await dialog.getByLabel('Class A up to % of the value').fill('80');
  await dialog.getByLabel('% of the stock (empty: not checked)').fill('101');
  await at(page, 'plan-save').click();
  await expect(dialog.getByRole('alert')).toContainText('or leave them empty');
  await dialog.getByLabel('% of the stock (empty: not checked)').fill('5');
  await dialog.getByLabel('Value in EUR (empty: not checked)').fill('');
  await dialog.getByLabel('Count class B every (days)').fill('60');
  await at(page, 'plan-save').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByText('Planned counts saved.')).toBeVisible();
  expect(await send('get', `/inventory/count-plans/${wh.id}`)).toMatchObject({
    active: false, b_days: 60, tolerance_percent: '5.00', tolerance_value: null,
  });

  // How far each class is, and which product is in which.
  await expect(at(page, 'plan-paused')).toBeVisible();
  const plan = page.locator('table').filter({ has: at(page, 'plan-class-A') });
  const of = (name: string) => plan.locator('tbody tr').filter({ has: at(page, `plan-class-${name}`) });
  await expect(of('A')).toContainText('800.00 EUR');
  await expect(of('A')).toContainText('1 of 1');
  await expect(of('B')).toContainText('60 days');
  await expect(of('C')).toContainText('2 of 2');
  await expect(at(page, 'plan-unknown')).toHaveText('1 product was used without a known cost. Check its class.');
  const list = at(page, 'plan-products');
  const row = (sku: string) => list.getByRole('row').filter({ hasText: sku });
  await expect(list.locator('tbody tr')).toHaveCount(4);
  await expect(row(much.code)).toContainText('Automatic (A)');
  await expect(row(some.code)).toContainText('Automatic (B)');
  await expect(row(little.code)).toContainText('20.00 EUR');
  await expect(row(unknown.code)).toContainText('3 pcs without a known cost');

  // The class of the product without a known cost is chosen by hand.
  await at(page, 'plan-filter').selectOption('Without a known cost');
  await expect(list.locator('tbody tr')).toHaveCount(1);
  await page.getByLabel(`Class of ${unknown.code}`).selectOption('Class A');
  await expect(at(page, 'plan-unknown')).toHaveCount(0);
  await expect(of('A')).toContainText('2 of 2');
  await at(page, 'plan-filter').selectOption('Class A');
  await expect(list.locator('tbody tr')).toHaveCount(2);
  await expect(page.getByLabel(`Class of ${unknown.code}`)).toHaveValue('A');
  // The product that takes the place of one that left shows its own class.
  await page.getByLabel(`Class of ${much.code}`).selectOption('Class C');
  await expect(list.locator('tbody tr')).toHaveCount(1);
  await expect(page.getByLabel(`Class of ${unknown.code}`)).toHaveValue('A');
  await page.getByLabel(`Class of ${unknown.code}`).selectOption('Automatic (C)');
  await expect(list).toContainText('No products match.');
  await at(page, 'plan-filter').selectOption('Class C');
  await expect(list.locator('tbody tr')).toHaveCount(3);
  await page.getByLabel(`Class of ${much.code}`).selectOption('Automatic (A)');
  await expect(list.locator('tbody tr')).toHaveCount(2);
  await at(page, 'plan-filter').selectOption('All classes');
  await at(page, 'plan-search').fill(some.code);
  await expect(list.locator('tbody tr')).toHaveCount(1);
  await expect(row(some.code)).toBeVisible();

  // One place of each class for a day.
  await at(page, 'plan-now').click();
  await expect(page).toHaveURL(/\/stock\/counts\/[0-9a-f-]{36}$/);
  const made = page.url().split('/').pop();
  await expect(at(page, 'count-detail-page')).toContainText('0/3 counted');
  await expect(at(page, 'count-detail-page').getByText('Planned', { exact: true })).toBeVisible();

  // Going back shows the same warehouse, with the count that is open.
  await page.goBack();
  await expect(at(page, 'plan-warehouse')).toHaveValue(wh.id);
  await expect(at(page, 'plan-now')).toHaveCount(0);
  await expect(of('A')).toContainText('0 of 1');
  await at(page, 'plan-open').click();
  await expect(page).toHaveURL(new RegExp(`/stock/counts/${made}$`));
  await at(page, 'count-back-list').click();
  await expect(at(page, `count-row-${made}`)).toContainText('Planned');
  errors.assertClean();
});

test('a refused count and a refused class show what is there now', async ({ page, request }) => {
  const send = sender(request);
  await warehouse(send, 'CPX');
  const wh = await warehouse(send, 'CPW');
  const goods = await product(send, wh.shelf, 'GOODS', 1, '5');
  await send('put', `/inventory/count-plans/${wh.id}`, { active: false, ...usual });

  await signInAsAdmin(page);
  await openPlan(page, wh.id);
  await expect(at(page, 'plan-now')).toBeEnabled();
  // Somebody else makes it first.
  const other = await send<{ count: Id & { number: string } }>('post', `/inventory/count-plans/${wh.id}/counts`);
  await at(page, 'plan-now').click();
  await expect(at(page, 'count-plan-page').getByRole('alert')).toContainText(`planned count ${other.count.number} is still open`);
  await expect(at(page, 'plan-open')).toHaveText(`Open count ${other.count.number}`);

  await page.route('**/count-plans/*/products/*', (route) =>
    route.fulfill({ status: 422, json: { error: 'validation', message: 'no such class' } }),
  );
  const choice = page.getByLabel(`Class of ${goods.code}`);
  await expect(choice).toHaveValue('');
  await choice.selectOption('Class C');
  await expect(at(page, 'count-plan-page').getByRole('alert')).toContainText('no such class');
  await expect(choice).toHaveValue('');
  await expect(choice).toBeEnabled();
});

test('the products come in parts, and a search that fails shows no old products', async ({ page, request }) => {
  const send = sender(request);
  await warehouse(send, 'CPX');
  const wh = await warehouse(send, 'CPW');
  await send('put', `/inventory/count-plans/${wh.id}`, { active: true, ...usual });
  const goods = (n: number) => ({
    product_id: randomUUID(), product_code: `P-${n}`, product_name: 'Goods', unit: 'pcs',
    class: 'C', computed_class: 'C', unknown_quantity: '0',
  });
  const all = Array.from({ length: 60 }, (_, n) => goods(n));
  await page.route('**/count-plans/*/products?*', (route) => {
    const query = new URL(route.request().url()).searchParams;
    if (query.get('q')) return route.abort();
    const from = Number(query.get('offset'));
    return route.fulfill({ json: { items: all.slice(from, from + Number(query.get('limit'))), total: 60 } });
  });

  await signInAsAdmin(page);
  await openPlan(page, wh.id);
  const rows = at(page, 'plan-products').locator('tbody tr');
  await expect(rows).toHaveCount(50);
  await expect(at(page, 'plan-now')).toBeDisabled();
  await at(page, 'plan-more').click();
  await expect(rows).toHaveCount(60);
  await expect(at(page, 'plan-more')).toHaveCount(0);
  await at(page, 'plan-search').fill('x');
  await expect(at(page, 'count-plan-page').getByRole('alert')).toBeVisible();
  await expect(rows).toHaveCount(0);
  await at(page, 'plan-search').fill('');
  await expect(rows).toHaveCount(50);
});

test('who may only read the stock sees the plan, and changes nothing', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  await warehouse(send, 'CPX');
  const wh = await warehouse(send, 'CPW');
  const goods = await product(send, wh.shelf, 'GOODS', 1, '5');
  await send('put', `/inventory/count-plans/${wh.id}`, { active: true, ...usual });
  const email = `${code('reader').toLowerCase()}@example.test`;
  await send('post', '/admin/users', { email, display_name: 'Reader', roles: ['sales'], disabled_modules: [] });

  await page.goto('/app/login');
  await at(page, 'login-dev-user').fill(email);
  await at(page, 'login-submit').click();
  await expect(at(page, 'active-user')).toBeVisible();
  await openPlan(page, wh.id);
  const row = at(page, 'plan-products').getByRole('row').filter({ hasText: goods.code });
  await expect(row).toContainText('Class A');
  await expect(row.getByRole('combobox')).toHaveCount(0);
  await expect(at(page, 'count-plan-page')).not.toContainText('EUR');
  await expect(at(page, 'plan-settings')).toHaveCount(0);
  await expect(at(page, 'plan-now')).toHaveCount(0);
  errors.assertClean();
});
