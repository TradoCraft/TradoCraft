import { expect, test } from '@playwright/test';
import { attachErrorCollector, openModule, reloadAndReturn, signInAsAdmin } from './support';

// The general customer fields on the customer form: delivery address, blocked state with a reason,
// and the contact fields, against the real API. The case makes its own customer, so it does not
// touch the seed. The checks that the server refuses documents for a blocked customer are API tests;
// a refusal answers 4xx, which the browser logs as a console error, so none is provoked here.

const tag = Date.now().toString(36);
const code = `E2E${tag}`.toUpperCase().slice(0, 20);

test('Customers: delivery address, blocked state and contact fields are saved and shown again', async ({
  page,
}) => {
  const errors = attachErrorCollector(page);
  const field = (name: string) => page.locator(`[data-target="customer-form-${name}"]`);
  const notice = page.locator('[data-target="customer-form-notice"]');
  const row = page.locator(`[data-target="customer-row-${code}"]`);

  const openCustomer = async () => {
    await page.locator('[data-target="customers-search"]').fill(code);
    await expect(row).toBeVisible();
    await row.click();
    await expect(field('code')).toHaveValue(code);
  };

  await signInAsAdmin(page);
  await openModule(page, 'nav-customers', /\/app\/customers$/);

  await test.step('create a customer with the new fields empty', async () => {
    await page.locator('[data-target="customers-create"]').click();
    await expect(field('delivery-same')).toBeChecked();
    await expect(field('blocked')).not.toBeChecked();
    await expect(field('delivery-street')).toHaveCount(0);
    await field('code').fill(code);
    await field('name').fill(`E2E customer ${tag}`);
    await field('save').click();
    await expect(notice).toHaveText('Saved');
    await expect(field('delivery-same')).toBeChecked();
  });

  await test.step('a delivery line without a country is refused before the server is asked', async () => {
    await field('delivery-same').uncheck();
    // The country starts as the main country.
    await expect(field('delivery-country-code')).toHaveValue('BE');
    await field('delivery-country-code').fill('');
    await field('delivery-city').fill('Gent');
    await expect(page.locator('[data-target="customer-form-delivery-country-code-error"]')).toBeVisible();
    await field('save').click();
    await expect(page.locator('[data-target="customer-form-error"]')).toContainText('delivery country');
  });

  await test.step('set the delivery address, block with a reason and save', async () => {
    await field('delivery-street').fill('Industrielaan 5');
    await field('delivery-postal-code').fill('9000');
    await field('delivery-country-code').fill('be');
    await field('website').fill('www.example.com');
    await field('mobile').fill('+32 470 00 00 00');
    await field('fax').fill('+32 3 555 01 01');
    await expect(field('blocked-reason')).toHaveCount(0);
    await field('blocked').check();
    await field('blocked-reason').fill('Unpaid invoices');
    await field('save').click();
    await expect(notice).toHaveText('Saved');
    await expect(page.locator('[data-target="customer-detail-drawer"] [data-target="customer-blocked-badge"]')).toBeVisible();
  });

  await test.step('after a reload both are shown, in the list and in the form', async () => {
    await reloadAndReturn(page, 'nav-customers', /\/app\/customers$/);
    await page.locator('[data-target="customers-search"]').fill(code);
    const badge = row.locator('[data-target="customer-blocked-badge"]');
    await expect(badge).toBeVisible();
    await expect(badge).toHaveAttribute('title', 'Unpaid invoices');
    await openCustomer();
    await expect(field('delivery-same')).not.toBeChecked();
    await expect(field('delivery-street')).toHaveValue('Industrielaan 5');
    await expect(field('delivery-postal-code')).toHaveValue('9000');
    await expect(field('delivery-city')).toHaveValue('Gent');
    await expect(field('delivery-country-code')).toHaveValue('BE');
    await expect(field('blocked')).toBeChecked();
    await expect(field('blocked-reason')).toHaveValue('Unpaid invoices');
    await expect(field('website')).toHaveValue('www.example.com');
    await expect(field('mobile')).toHaveValue('+32 470 00 00 00');
    await expect(field('fax')).toHaveValue('+32 3 555 01 01');
  });

  await test.step('the blocked filter lists it; unblock and go back to the main address', async () => {
    await page.locator('[data-target="customers-blocked-filter"]').selectOption('blocked');
    await expect(row).toBeVisible();
    await page.locator('[data-target="customers-blocked-filter"]').selectOption('not_blocked');
    await expect(row).toHaveCount(0);
    await page.locator('[data-target="customers-blocked-filter"]').selectOption('all');
    await expect(row).toBeVisible();

    await row.click();
    await field('blocked').uncheck();
    await expect(field('blocked-reason')).toHaveCount(0);
    await field('delivery-same').check();
    await field('save').click();
    await expect(notice).toHaveText('Saved');
    await expect(row.locator('[data-target="customer-blocked-badge"]')).toHaveCount(0);
    await expect(field('blocked')).not.toBeChecked();
    await expect(field('delivery-same')).toBeChecked();
    await expect(field('website')).toHaveValue('www.example.com');
  });

  errors.assertClean();
});
