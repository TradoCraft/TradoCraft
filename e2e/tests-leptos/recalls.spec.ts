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

async function product(send: Send, tracking: string) {
  const wh = await send<Id>('post', '/inventory/warehouses', { code: code('RCWH'), name: 'Recall' });
  const shelf = await send<Id>('post', '/inventory/locations', { warehouse_id: wh.id, code: 'S-01' });
  const sku = code('RCPUMP');
  const { id } = await send<Id>('post', '/products', {
    code: sku, name: 'Recalled pump', unit: 'pcs', tracking, product_type: 'purchased',
  });
  const receive = (body: object) => send<Moved>('post', '/inventory/receipts', {
    id: randomUUID(), location_id: shelf.id, product_id: id, quantity: '1', unit_cost: '2', ...body,
  });
  const ship = (body: object) => send('post', '/inventory/issues', {
    id: randomUUID(), location_id: shelf.id, product_id: id, quantity: '1', reason: 'shipment', ...body,
  });
  return { sku, receive, ship };
}

async function customer(send: Send, prefix: string) {
  const name = code(prefix);
  const [zone] = await send<Id[]>('get', '/price-zones');
  const email = `${name.toLowerCase()}@example.test`;
  const { id } = await send<Id>('post', '/customers', {
    code: name, name, price_zone_id: zone.id, language: 'nl', email,
  });
  return { id, name, email };
}

test('goods are called back from the trace until every customer was dealt with', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { sku, receive, ship } = await product(send, 'serial');
  const serial = code('RCSN');
  const { serial_unit_id: unit } = await receive({ serial_number: serial });
  const buyer = await customer(send, 'RCBUYER');
  const other = await customer(send, 'RCOTHER');
  await ship({ serial_unit_id: unit, customer_id: buyer.id });

  await signInAsAdmin(page);
  await page.goto(`/app/stock/serials/${unit}/trace`);
  await at(page, 'recall-start').click();
  await at(page, 'recall-start-confirm').click();
  await expect(page.getByRole('dialog').getByRole('alert')).toHaveText('Give a reason.');
  await at(page, 'recall-reason').fill('The seal leaks');
  await at(page, 'recall-start-confirm').click();
  await expect(page).toHaveURL(/\/app\/stock\/recalls\/[0-9a-f-]{36}$/);
  await expect(at(page, 'recall-status')).toHaveText('Open');
  await expect(at(page, 'recall-facts')).toContainText('The seal leaks');
  await expect(at(page, 'recall-facts')).toContainText(serial);
  const rows = at(page, 'recall-customers').locator('tbody tr');
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText(buyer.name);
  await expect(rows).toContainText(`${sku} ${serial} · 1 pcs`);
  await expect(page.getByRole('button', { name: 'Close the recall' })).toBeDisabled();

  // One the trace could not find.
  await page.getByRole('button', { name: 'Add customer' }).click();
  await page.getByRole('dialog').getByLabel('Customer').fill(other.name);
  await page.getByRole('option', { name: new RegExp(other.name) }).click();
  await page.getByRole('dialog').getByLabel('Note').fill('Bought it second-hand');
  await page.getByRole('dialog').getByRole('button', { name: 'Save' }).click();
  await expect(rows).toHaveCount(2);
  const added = rows.filter({ hasText: other.name });
  await expect(added).toContainText('Added by hand');
  await expect(added).toContainText('Bought it second-hand');

  await added.getByRole('button', { name: /^Edit/ }).click();
  await page.getByRole('dialog').getByRole('checkbox').check();
  await page.getByRole('dialog').getByRole('button', { name: 'Save' }).click();
  await expect(at(page, 'recall-progress')).toHaveText('1 of 2 dealt with');
  await expect(added).toContainText('Bought it second-hand');

  // Write to the one who is left.
  await at(page, 'recall-mail').click();
  await expect(at(page, 'recall-mail-about')).toContainText(serial);
  const people = at(page, 'recall-mail-recipient');
  await at(page, 'recall-mail-save').click();
  await expect(people).toHaveCount(1);
  await expect(people).toContainText('Missing subject or message in this language');
  await expect(at(page, 'recall-mail-send')).toBeDisabled();
  await at(page, 'recall-mail-language').selectOption('nl');
  await at(page, 'recall-mail-subject').fill('Terugroep voor {{customer.name}}');
  await at(page, 'recall-mail-body').fill('Dit kocht u:\n{{goods}}');
  await expect(at(page, 'recall-mail-stale')).toBeVisible();
  // The text of a language stays when another is looked at.
  await at(page, 'recall-mail-language').selectOption('fr');
  await expect(at(page, 'recall-mail-subject')).toHaveValue('');
  await at(page, 'recall-mail-language').selectOption('nl');
  await expect(at(page, 'recall-mail-subject')).toHaveValue('Terugroep voor {{customer.name}}');
  await at(page, 'recall-mail-save').click();
  await expect(people).toContainText(`Terugroep voor ${buyer.name}`);
  await expect(people).toContainText(serial);
  await expect(people).not.toContainText('Missing');

  // A change after the preview has to be looked at first.
  await at(page, 'recall-mail-subject').fill('Terugroep');
  await expect(at(page, 'recall-mail-send')).toBeDisabled();
  await at(page, 'recall-mail-save').click();
  await expect(at(page, 'recall-mail-stale')).toHaveCount(0);
  await at(page, 'recall-mail-send').click();
  await expect(page.getByRole('dialog')).toContainText('One customer gets a mail.');
  await at(page, 'recall-mail-confirm').click();
  await expect(at(page, 'recall-mail-history')).toContainText(buyer.email);
  await expect(at(page, 'recall-mail-send')).toBeDisabled();

  await page.getByRole('link', { name: '← Recall', exact: true }).click();
  await expect(rows.filter({ hasText: buyer.name })).toContainText(/Queued|Sent/);
  await rows.filter({ hasText: buyer.name }).getByRole('button', { name: /^Edit/ }).click();
  await page.getByRole('dialog').getByRole('checkbox').check();
  await page.getByRole('dialog').getByRole('button', { name: 'Save' }).click();
  await expect(at(page, 'recall-progress')).toHaveText('2 of 2 dealt with');
  await page.getByRole('button', { name: 'Close the recall' }).click();
  await expect(at(page, 'recall-status')).toHaveText('Closed');
  await expect(rows.first().getByRole('button')).toHaveCount(0);

  // The list shows the open ones at first, and keeps what was chosen.
  await openModule(page, 'nav-stock', /\/app\/stock$/);
  await at(page, 'stock-nav-recalls').click();
  await at(page, 'recalls-search').fill(serial);
  await expect(at(page, 'recalls-page')).toContainText('No recalls match.');
  await at(page, 'recalls-status').selectOption('closed');
  const listed = at(page, 'recalls-page').locator('tbody tr');
  await expect(listed).toHaveCount(1);
  await expect(listed).toContainText('2 of 2');
  await listed.getByRole('link').click();
  await page.getByRole('button', { name: 'Open again' }).click();
  await expect(at(page, 'recall-status')).toHaveText('Open');
  await page.getByRole('link', { name: '← Recalls' }).click();
  await expect(at(page, 'recalls-status')).toHaveValue('closed');
  await expect(at(page, 'recalls-search')).toHaveValue(serial);
  errors.assertClean();
});

test('a recall says what can still go wrong', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { receive, ship } = await product(send, 'lot');
  const lot = code('RCLOT');
  const { lot_id } = await receive({ quantity: '5', lot_number: lot });
  await ship({ lot_id });
  const made = await send<{ recall: Id }>('post', '/inventory/recalls', { lot_id, reason: 'Cracks' });

  await signInAsAdmin(page);
  await page.goto(`/app/stock/recalls/${made.recall.id}`);
  await expect(at(page, 'recall-warning')).toHaveText([
    /can still be shipped and used/,
    /without a customer being named/,
  ]);
  await expect(at(page, 'recall-customers')).toContainText('No customers on the list.');
  await expect(at(page, 'recall-mail')).toHaveCount(0);
  await at(page, 'recall-lot').click();
  await expect(page).toHaveURL(new RegExp(`/stock/lots/${lot_id}$`));
  errors.assertClean();
});

test('there is one open recall of the same goods', async ({ page, request }) => {
  const send = sender(request);
  const { receive } = await product(send, 'lot');
  const { lot_id } = await receive({ lot_number: code('RCLOT') });
  await send('post', '/inventory/recalls', { lot_id, reason: 'Cracks' });
  await signInAsAdmin(page);
  await page.goto(`/app/stock/lots/${lot_id}/trace`);
  await at(page, 'recall-start').click();
  await at(page, 'recall-reason').fill('Cracks again');
  await at(page, 'recall-start-confirm').click();
  await expect(page.getByRole('dialog').getByRole('alert')).toContainText('an open recall of this already');
  await page.getByRole('link', { name: 'See the open recalls' }).click();
  await expect(page).toHaveURL(/\/app\/stock\/recalls$/);
});

test('a PDF goes along, as long as it may go to customers', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const send = sender(request);
  const { receive } = await product(send, 'lot');
  const { lot_id } = await receive({ lot_number: code('RCLOT') });
  const { recall } = await send<{ recall: Id }>('post', '/inventory/recalls', { lot_id, reason: 'Cracks' });
  const buyer = await customer(send, 'RCBUYER');
  await send('post', `/inventory/recalls/${recall.id}/customers`, { customer_id: buyer.id, note: '' });
  const title = code('RCDOC');
  const doc = await send<Id>('post', '/kb/documents', { title, kind: 'technical_memo' });
  const upload = await request.put(`${api}/kb/documents/${doc.id}/draft/nl`, {
    headers: { ...asAdmin, 'content-type': 'application/pdf' },
    params: { filename: 'terugroep.pdf' },
    data: Buffer.from('%PDF-1.7 recall'),
  });
  expect(upload.ok()).toBeTruthy();
  await send('post', `/kb/documents/${doc.id}/publish`);
  const share = (customer_shareable: boolean) =>
    send('put', `/kb/documents/${doc.id}/revisions/1/customer-sharing`, { customer_shareable });
  await share(true);

  await signInAsAdmin(page);
  await page.goto(`/app/stock/recalls/${recall.id}/mail`);
  await at(page, 'recall-mail-document').selectOption({ label: title });
  await expect(at(page, 'recall-mail-revision')).toHaveValue('1');
  await at(page, 'recall-mail-language').selectOption('nl');
  await at(page, 'recall-mail-subject').fill('Terugroep');
  await at(page, 'recall-mail-body').fill('Zie de bijlage.');
  await at(page, 'recall-mail-save').click();
  const person = at(page, 'recall-mail-recipient');
  const download = page.waitForEvent('download');
  await person.getByRole('button', { name: 'terugroep.pdf' }).click();
  expect((await download).suggestedFilename()).toBe('terugroep.pdf');
  await expect(at(page, 'recall-mail-send')).toBeEnabled();

  await share(false);
  await page.reload();
  await expect(at(page, 'recall-mail-document')).toHaveValue('');
  await expect(at(page, 'recall-mail-stale')).toBeVisible();
  await expect(at(page, 'recall-mail-send')).toBeDisabled();
  await at(page, 'recall-mail-save').click();
  await expect(person).toContainText('Zie de bijlage.');
  await expect(person.getByRole('button')).toHaveCount(0);
  await expect(at(page, 'recall-mail-send')).toBeEnabled();
  errors.assertClean();
});
