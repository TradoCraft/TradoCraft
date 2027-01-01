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

const at = (page: Page, target: string) => page.locator(`[data-target="${target}"]`);

type Line = { id: string; product_id: string; round: number };

/** A warehouse where three products of ten were counted: one right, one too few, one too many. */
async function counted(send: Send) {
  const wh = code('ACC');
  const { id } = await send<Id>('post', '/inventory/warehouses', { code: wh, name: 'Accuracy' });
  const shelf = await send<Id>('post', '/inventory/locations', { warehouse_id: id, code: 'S-01' });
  const goods = async (prefix: string, found: number) => {
    const sku = code(prefix);
    const product = await send<Id>('post', '/products', { code: sku, name: 'Goods', unit: 'pcs' });
    await send('post', '/inventory/receipts', {
      id: randomUUID(), location_id: shelf.id, product_id: product.id, quantity: '10', unit_cost: '5',
    });
    return { id: product.id, code: sku, found };
  };
  const products = { right: await goods('RIGHT', 10), few: await goods('FEW', 6), many: await goods('MANY', 11) };
  await send('put', `/inventory/count-plans/${id}`, {
    active: false, period_months: 12, a_share: '80', b_share: '95', a_days: 30, b_days: 90, c_days: 365,
  });
  const count = await send<{ count: Id; lines: Line[] }>('post', '/inventory/counts', { warehouse_id: id, note: '' });
  await send('put', `/inventory/counts/${count.count.id}/lines`, {
    entries: count.lines.map((l) => ({
      line_id: l.id,
      round: l.round,
      counted_quantity: `${Object.values(products).find((p) => p.id === l.product_id)!.found}`,
    })),
  });
  await send('post', `/inventory/counts/${count.count.id}/post`);
  return { id, code: wh, ...products };
}

test('the report shows how often the stock was right, and keeps its choice', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const wh = await counted(send);
  const empty = await send<Id>('post', '/inventory/warehouses', { code: code('NONE'), name: 'Not counted' });

  await signInAsAdmin(page);
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-counts').click();
  await at(page, 'counts-accuracy').click();
  await expect(at(page, 'accuracy-months')).toHaveValue('12');
  await expect(at(page, 'accuracy-total')).toBeVisible();
  await at(page, 'accuracy-warehouse').selectOption(empty.id);
  await expect(at(page, 'accuracy-none')).toHaveText('Nothing was counted in this period.');

  await at(page, 'accuracy-warehouse').selectOption(wh.id);
  await expect(at(page, 'accuracy-total')).toHaveText('33.3% right');
  await expect(at(page, 'accuracy-details')).toHaveText('1 of 3 lines · surplus 5.00 EUR · missing 20.00 EUR');
  await expect(at(page, 'accuracy-classes').getByRole('row', { name: 'Class C' })).toContainText('1 of 3');
  await expect(at(page, 'accuracy-by-month').locator('tbody tr')).toHaveCount(1);
  // The largest difference first; what was right is not there.
  const products = at(page, 'accuracy-products').locator('tbody tr');
  await expect(products).toHaveCount(2);
  await expect(products.first()).toContainText(wh.few.code);
  await expect(products.first()).toContainText('20.00 EUR');
  await expect(products.last()).toContainText(wh.many.code);

  const asked = page.waitForRequest((r) => r.url().includes('/count-accuracy?'));
  await at(page, 'accuracy-months').selectOption('Last month');
  const from = new URL((await asked).url()).searchParams.get('from')!;
  const days = (Date.now() - Date.parse(from)) / 86_400_000;
  expect(days).toBeGreaterThan(27);
  expect(days).toBeLessThan(33);
  await expect(at(page, 'accuracy-total')).toHaveText('33.3% right');

  // Back from a product the same report is there.
  await at(page, 'accuracy-products').getByRole('link', { name: wh.few.code }).click();
  await expect(page).toHaveURL(new RegExp(`/stock/products/${wh.few.id}`));
  await page.goBack();
  await expect(at(page, 'accuracy-warehouse')).toHaveValue(wh.id);
  await expect(at(page, 'accuracy-months')).toHaveValue('1');
  await expect(at(page, 'accuracy-total')).toHaveText('33.3% right');
  errors.assertClean();
});

test('a link with an unknown warehouse shows all warehouses', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  await counted(sender(request));
  await signInAsAdmin(page);
  await page.goto(`/app/stock/counts/accuracy?months=3&warehouse=${randomUUID()}`);
  await expect(at(page, 'accuracy-total')).toBeVisible();
  await expect(at(page, 'accuracy-warehouse')).toHaveValue('');
  await expect(at(page, 'accuracy-months')).toHaveValue('3');
  await expect(page).toHaveURL(/accuracy\?months=3$/);
  errors.assertClean();
});

test('who may not see costs sees no values', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const wh = await counted(send);
  const email = `${code('acc-reader').toLowerCase()}@example.test`;
  await send('post', '/admin/users', { email, display_name: 'Reader', roles: ['sales'], disabled_modules: [] });
  await page.goto('/app/login');
  await at(page, 'login-dev-user').fill(email);
  await at(page, 'login-submit').click();
  await expect(at(page, 'active-user')).toBeVisible();
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-counts').click();
  await at(page, 'counts-accuracy').click();
  await at(page, 'accuracy-warehouse').selectOption(wh.id);
  await expect(at(page, 'accuracy-details')).toHaveText('1 of 3 lines');
  await expect(page.getByRole('heading', { name: 'Products with the most wrong lines' })).toBeVisible();
  await expect(at(page, 'accuracy-products').locator('tbody tr')).toHaveCount(2);
  await expect(at(page, 'count-accuracy-page')).not.toContainText('EUR');
  errors.assertClean();
});

test.describe('where it is still yesterday', () => {
  test.use({ timezoneId: 'America/Los_Angeles' });

  test('the period starts by the date of the server', async ({ page }) => {
    await page.clock.setFixedTime('2026-12-15T01:00:00Z');
    await signInAsAdmin(page);
    await openModule(page, 'nav-stock', /\/app\/stock$/);
    await at(page, 'stock-nav-counts').click();
    await at(page, 'counts-accuracy').click();
    const asked = page.waitForRequest((r) => r.url().includes('/count-accuracy?') && r.url().includes('from=2026-11'));
    await at(page, 'accuracy-months').selectOption('Last month');
    expect(new URL((await asked).url()).searchParams.get('from')).toBe('2026-11-15');
  });
});
