import { APIRequestContext, expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

const day = (offset: number): string => {
  const d = new Date();
  d.setDate(d.getDate() + offset);
  return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
};

/** The first Monday at least a week ahead, so the work centre is open that day. */
const monday = (): string => {
  let offset = 7;
  while (new Date(`${day(offset)}T12:00:00`).getDay() !== 1) offset += 1;
  return day(offset);
};

const code = (prefix: string): string => unique(prefix).replace(' ', '-');

function sender(request: APIRequestContext) {
  return async <T>(method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> => {
    const response = await request[method](`${api}${path}`, { headers: asAdmin, data });
    expect(response.ok(), `${method} ${path}: ${await response.text()}`).toBeTruthy();
    return (response.status() === 204 ? undefined : await response.json()) as T;
  };
}

type Id = { id: string };

test('delivery dates per line on a quotation and an order', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { items: [customer] } = await send<{ items: Id[] }>('get', '/customers?limit=1');
  const product = await send<Id>('post', '/products', { code: code('DATED'), name: 'Dated', product_type: 'purchased' });
  for (const zone of await send<Id[]>('get', '/price-zones')) {
    await send('post', `/products/${product.id}/prices`, { zone_id: zone.id, unit_price: '10', valid_from: '2020-01-01' });
  }
  const quotation = await send<Id & { number: string }>('post', '/quotations', {
    customer_id: customer.id,
    lines: [1, 2].map((quantity) => ({ product_id: product.id, quantity })),
  });

  await signInAsAdmin(page);
  await openModule(page, 'nav-quotations', /\/app\/quotations$/);
  await page.locator('[data-target="quotations-table"]').getByText(quotation.number).click();
  const dates = page.locator('[data-target="quotation-line-delivery-date"]');
  await expect(dates).toHaveCount(2);
  await dates.nth(1).fill(day(30));
  await page.locator('[data-target="quotation-save"]').click();
  await expect
    .poll(async () =>
      (await send<{ lines: Array<{ delivery_date: string | null }> }>('get', `/quotations/${quotation.id}`)).lines.map(
        (l) => l.delivery_date,
      ),
    )
    .toEqual([null, day(30)]);

  await send('post', `/quotations/${quotation.id}/send`, {});
  const converted = await send<{ order: Id }>('post', `/quotations/${quotation.id}/convert`, {
    customer_reference: 'E2E',
  });
  const orderId = converted.order.id;
  const { order } = await send<{ order: { number: string } }>('get', `/orders/${orderId}`);
  const stored = async () =>
    (await send<{ lines: Array<{ delivery_date: string | null }> }>('get', `/orders/${orderId}`)).lines.map(
      (l) => l.delivery_date,
    );

  await openModule(page, 'nav-orders', /\/app\/orders$/);
  await page.locator('[data-target="orders-table"]').getByText(order.number).click();
  await expect(page.locator('[data-target="order-lines-table"]')).toContainText(day(30));
  await page.locator('[data-target="order-edit-toggle"]').click();
  await expect(page.locator('[data-target="order-edit-line-date-2"]')).toHaveValue(day(30));
  await page.locator('[data-target="order-edit-line-date-1"]').fill(day(20));
  await page.locator('[data-target="order-edit-line-date-2"]').fill('');
  await page.locator('[data-target="order-edit-save"]').click();
  await expect.poll(stored).toEqual([day(20), null]);
  await expect(page.locator('[data-target="order-lines-table"]')).toContainText(day(20));
  errors.assertClean();
});

test('saving a renovation quotation keeps its opportunity and its reduced VAT rate', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const zones = await send<Id[]>('get', '/price-zones');
  const customer = await send<Id>('post', '/customers', {
    code: code('RENO').toUpperCase(), name: 'Renovation', country_code: 'BE', price_zone_id: zones[0].id,
  });
  const product = await send<Id>('post', '/products', { code: code('BOILER'), name: 'Boiler', product_type: 'purchased' });
  await send('post', `/products/${product.id}/prices`, { zone_id: zones[0].id, unit_price: '10', valid_from: '2020-01-01' });
  const opportunity = await send<Id>('post', '/opportunities', {
    title: 'Renovation', customer_id: customer.id, building_construction_year: 1980,
  });
  const quotation = await send<Id & { number: string }>('post', '/quotations', {
    customer_id: customer.id, opportunity_id: opportunity.id, purpose: 'installation',
    lines: [{ product_id: product.id, quantity: 1 }],
  });
  const stored = async () => {
    const q = await send<{
      opportunity_id: string | null;
      building_construction_year: number | null;
      lines: Array<{ vat_rate: string; delivery_date: string | null }>;
    }>('get', `/quotations/${quotation.id}`);
    return [q.opportunity_id, q.building_construction_year, Number(q.lines[0].vat_rate), q.lines[0].delivery_date];
  };
  expect(await stored()).toEqual([opportunity.id, 1980, 6, null]);

  await signInAsAdmin(page);
  await openModule(page, 'nav-quotations', /\/app\/quotations$/);
  await page.locator('[data-target="quotations-table"]').getByText(quotation.number).click();
  await page.locator('[data-target="quotation-line-delivery-date"]').fill(day(30));
  await page.locator('[data-target="quotation-save"]').click();
  await expect.poll(async () => (await stored())[3]).toBe(day(30));
  expect(await stored()).toEqual([opportunity.id, 1980, 6, day(30)]);
  errors.assertClean();
});

test('free slots and the order of the work of a day', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const centreCode = code('SLOT');
  const centre = await send<Id>('post', '/production/work-centres', { code: centreCode, name: centreCode });
  const part = await send<Id>('post', '/products', { code: code('SPART'), name: 'Part', product_type: 'purchased' });
  const productCode = code('SLOTTED');
  const product = await send<Id>('post', '/products', { code: productCode, name: productCode, product_type: 'manufactured' });
  const bom = await send<Id>('post', `/products/${product.id}/boms`, {});
  await send('put', `/boms/${bom.id}`, { lines: [{ component_product_id: part.id, quantity: '1' }] });
  await send('put', `/boms/${bom.id}/routing`, {
    operations: [{ name: 'Weld', work_centre_id: centre.id, setup_minutes: 60 }],
  });
  await send('post', `/boms/${bom.id}/activate`);

  const start = monday();
  const orders: Array<{ id: string; number: string; op: string }> = [];
  for (let n = 0; n < 2; n += 1) {
    const { id } = await send<Id>('post', '/production-orders', { product_id: product.id, quantity: '1' });
    const detail = await send<{ number: string; operations: Id[] }>('get', `/production-orders/${id}`);
    const op = detail.operations[0].id;
    await send('put', `/production-orders/${id}/operations/${op}/move?force=true`, {
      work_centre_id: centre.id,
      planned_start: start,
      planned_end: start,
    });
    orders.push({ id, number: detail.number, op });
  }

  await signInAsAdmin(page);
  await openModule(page, 'nav-production', /\/app\/production$/);
  await expect(page.getByRole('button', { name: 'Next', exact: true })).toBeVisible();
  await page.getByRole('link', { name: 'Planning board' }).click();
  const row = page.getByRole('row').filter({ has: page.getByRole('rowheader', { name: new RegExp(centreCode) }) });
  await row.getByRole('button', { name: 'Order of the work' }).click();
  const queue = page.getByRole('dialog', { name: `Order of the work · ${centreCode}` });
  const items = queue.getByRole('list', { name: 'Waiting work' }).getByRole('listitem');
  await expect(items).toHaveText([new RegExp(orders[0].number), new RegExp(orders[1].number)]);
  await queue.getByRole('button', { name: `Earlier: ${orders[1].number} · Weld` }).click();
  await expect(items).toHaveText([new RegExp(orders[1].number), new RegExp(orders[0].number)]);
  await queue.getByRole('button', { name: 'Save order' }).click();
  await expect(queue.getByText('Order saved.')).toBeVisible();
  await expect(queue.getByRole('button', { name: 'Save order' })).toHaveCount(0);
  await queue.getByRole('button', { name: 'Close', exact: true }).last().click();
  await expect(row.getByRole('listitem').or(row.getByRole('link', { name: /Weld/ })).first()).toContainText(orders[1].number);

  await page.goto(`/app/production/${orders[0].id}`);
  await page.getByRole('button', { name: 'Find a free slot' }).click();
  const slots = page.getByRole('dialog', { name: /Find a free slot/ });
  const own = slots.getByRole('row').filter({ hasText: centreCode });
  await expect(own.getByRole('button', { name: 'Move here' })).toBeVisible();
  await slots.getByLabel('Not before').fill(start);
  await expect(own).toContainText('Planned here now');
  await slots.getByLabel('Not before').fill(day(0));
  await own.getByRole('button', { name: 'Move here' }).click();
  await expect(slots).toHaveCount(0);
  await expect(page.getByText(/Operation moved\./)).toBeVisible();
  const moved = await send<{ operations: Array<{ planned_start: string }> }>('get', `/production-orders/${orders[0].id}`);
  expect(moved.operations[0].planned_start < start).toBeTruthy();
  errors.assertClean();
});

test('demand forecasts are entered, changed and deleted', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const productCode = code('FORECAST');
  await send('post', '/products', { code: productCode, name: 'Forecast', product_type: 'purchased' });
  const year = new Date().getFullYear() + 1;

  await signInAsAdmin(page);
  await openModule(page, 'nav-mrp', /\/app\/mrp$/);
  await page.getByRole('link', { name: 'Demand forecasts' }).click();
  await expect(page).toHaveURL(/\/app\/mrp\/forecasts$/);
  await page.getByRole('button', { name: 'New forecast' }).click();
  const form = page.getByRole('dialog', { name: 'New forecast' });
  await form.getByRole('combobox', { name: 'Product' }).fill(productCode);
  await form.getByRole('option', { name: new RegExp(productCode) }).click();
  await form.getByLabel('A day in the first period').fill(`${year}-01-15`);
  await form.getByLabel('Number of periods').fill('2');
  await form.getByLabel('Expected quantity per period').fill('12.5');
  await form.getByRole('button', { name: 'Save', exact: true }).click();
  const rows = page.getByRole('row').filter({ hasText: productCode });
  await expect(rows).toHaveCount(2);
  const january = rows.filter({ hasText: `January ${year}` });
  await expect(january.getByRole('cell', { name: '12.5', exact: true })).toHaveCount(2);

  await january.getByRole('button', { name: 'Change', exact: true }).click();
  const change = page.getByRole('dialog', { name: 'Change' });
  await change.getByLabel('Expected quantity').fill('20');
  await change.getByRole('button', { name: 'Save', exact: true }).click();
  await expect(january.getByRole('cell', { name: '20', exact: true })).toHaveCount(2);

  await january.getByRole('button', { name: 'Delete', exact: true }).click();
  await page.getByRole('dialog', { name: 'Delete' }).getByRole('button', { name: 'Delete', exact: true }).click();
  await expect(rows).toHaveCount(1);
  errors.assertClean();
});
