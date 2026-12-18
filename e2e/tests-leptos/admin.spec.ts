import { expect, Page, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, reloadAndReturn, signInAsAdmin, unique } from './support';

// Administration in the Leptos web UI, against the real API and the dev seed: users (create and edit),
// VAT rates, a company module switch, a CSV import (dry run with per-row errors, saved mapping, clean
// check, apply) and the audit trail filter. The tests share one database, so they run in order and
// each restores what it changes that others could notice (the module switch).

test.describe.configure({ mode: 'serial' });

const tag = Date.now().toString(36);
const mappingName = `E2E mapping ${tag}`;

async function openSection(page: Page, key: string): Promise<void> {
  await openModule(page, 'nav-admin', /\/app\/admin$/);
  await page.locator(`[data-target="admin-section-${key}"]`).click();
  await expect(page).toHaveURL(new RegExp(`/app/admin/${key}$`));
}

test('Admin users: create a user, then edit roles, modules and status', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const email = `e2e.${tag}@example.test`;
  const name = unique('Erik Example');
  const renamed = `${name} (moved)`;
  const row = () => page.locator('[data-target^="admin-user-row-"]').filter({ hasText: email });

  await signInAsAdmin(page);

  await test.step('the admin page opens on Users and marks the navigation', async () => {
    await openModule(page, 'nav-admin', /\/app\/admin$/);
    await expect(page.locator('[data-target="admin-users"]')).toBeVisible();
    await expect(page.locator('[data-target="nav-admin"]')).toHaveClass(/active/);
    await page.locator('[data-target="admin-section-users"]').click();
    await expect(page).toHaveURL(/\/app\/admin\/users$/);
    await expect(page.locator('[data-target="nav-admin"]')).toHaveClass(/active/);
  });

  await test.step('create a user with one role and a module switched off', async () => {
    await page.locator('[data-target="admin-users-new"]').click();
    const save = page.locator('[data-target="admin-user-save"]');
    await expect(save).toBeDisabled();
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.locator('[data-target="admin-user-role-sales"]').check();
    await page.locator('[data-target="admin-user-module-kb"]').uncheck();
    await expect(save).toBeEnabled();
    await save.click();
    await expect(page.locator('[data-target="admin-users-notice"]')).toHaveText('User added');
    await expect(row()).toContainText('Sales');
    await expect(row()).toContainText('Knowledge base');
    await expect(row()).toContainText('Not signed in yet');
  });

  await test.step('edit the name, add a role and deactivate', async () => {
    await page.locator('[data-target="admin-users-search"]').fill(email);
    await row().getByRole('button', { name: `Edit ${name}` }).click();
    await expect(page.locator('[data-target="admin-user-email-text"]')).toHaveText(email);
    await page.getByLabel('Name', { exact: true }).fill(renamed);
    await page.locator('[data-target="admin-user-role-support"]').check();
    await page.locator('[data-target="admin-user-active"]').uncheck();
    await page.locator('[data-target="admin-user-save"]').click();
    await expect(page.locator('[data-target="admin-users-notice"]')).toHaveText('Saved');
    await expect(row()).toContainText(renamed);
    await expect(row()).toContainText('inactive');
    await page.locator('[data-target="admin-users-filter"]').selectOption('active');
    await expect(row()).toHaveCount(0);
    await page.locator('[data-target="admin-users-filter"]').selectOption('inactive');
    await expect(row()).toHaveCount(1);
  });

  await test.step('the API has the changes', async () => {
    const res = await request.get(`${api}/admin/users`, { headers: asAdmin });
    expect(res.ok()).toBeTruthy();
    const user = (await res.json()).find((u: { email: string }) => u.email === email);
    expect(user).toMatchObject({
      display_name: renamed,
      roles: ['sales', 'support'],
      disabled_modules: ['kb'],
      active: false,
    });
  });

  errors.assertClean();
});

test('Admin VAT rates: add, edit and delete a rule', async ({ page }) => {
  const errors = attachErrorCollector(page);
  const notes = unique('E2E rule');
  const item = () => page.locator('[data-target^="admin-vat-rate-"]').filter({ hasText: notes });

  await signInAsAdmin(page);
  await openSection(page, 'vat');

  await test.step('validation is shown before anything is sent', async () => {
    await page.locator('[data-target="admin-vat-add"]').click();
    await page.locator('[data-target="admin-vat-country"]').fill('L');
    await page.locator('[data-target="admin-vat-save"]').click();
    await expect(page.locator('[data-target="admin-vat-editor-error"]')).toContainText('two letters');
  });

  await test.step('add an intermediate rate for Iceland', async () => {
    await page.locator('[data-target="admin-vat-country"]').fill('is');
    await page.locator('[data-target="admin-vat-category"]').selectOption('intermediate');
    await page.locator('[data-target="admin-vat-rate"]').fill('8');
    await page.locator('[data-target="admin-vat-start"]').fill('2031-01-01');
    await page.locator('[data-target="admin-vat-close-previous"]').uncheck();
    await page.locator('[data-target="admin-vat-notes"]').fill(notes);
    await page.locator('[data-target="admin-vat-save"]').click();
    await expect(page.locator('[data-target="admin-vat-notice"]')).toHaveText('Saved');
    await page.locator('[data-target="admin-vat-filter"]').selectOption('IS');
    await expect(item()).toContainText('IS · Intermediate · 8 %');
    await expect(item()).toContainText('2031-01-01 – Ongoing');
  });

  await test.step('edit the rate', async () => {
    await item().getByRole('button', { name: /^Edit / }).click();
    await page.locator('[data-target="admin-vat-rate"]').fill('7.5');
    await page.locator('[data-target="admin-vat-end"]').fill('2031-12-31');
    await page.locator('[data-target="admin-vat-save"]').click();
    await expect(item()).toContainText('IS · Intermediate · 7.5 %');
    await expect(item()).toContainText('2031-01-01 – 2031-12-31');
  });

  await test.step('delete it after confirmation', async () => {
    await item().getByRole('button', { name: /^Delete / }).click();
    await item().locator('[data-target^="admin-vat-delete-confirm-"]').click();
    await expect(item()).toHaveCount(0);
  });

  errors.assertClean();
});

test('Admin modules: switch a module off for the company and back on', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const modules = async () =>
    (await (await request.get(`${api}/admin/modules`, { headers: asAdmin })).json()) as {
      code: string;
      requires: string[];
      enabled: boolean;
    }[];
  // A module nothing else needs, so switching it off moves nothing else along.
  const all = await modules();
  const leaf = all.find((m) => m.enabled && !all.some((o) => o.requires.includes(m.code)))!;
  expect(leaf).toBeTruthy();
  const enabled = async () => (await modules()).find((m) => m.code === leaf.code)!.enabled;
  const toggle = page.locator(`[data-target="admin-module-${leaf.code}"]`);
  const state = page.locator(`[data-target="admin-module-state-${leaf.code}"]`);
  const save = page.locator('[data-target="admin-modules-save"]');

  await signInAsAdmin(page);
  await openSection(page, 'modules');

  await test.step('switch it off and save', async () => {
    await expect(save).toBeDisabled();
    await toggle.uncheck();
    await expect(state).toHaveText('Off');
    await save.click();
    await expect(page.locator('[data-target="admin-modules-notice"]')).toHaveText('Modules saved');
    await expect.poll(enabled).toBe(false);
  });

  await test.step('switch it on again', async () => {
    await toggle.check();
    await expect(state).toHaveText('On');
    await save.click();
    await expect.poll(enabled).toBe(true);
    await expect(save).toBeDisabled();
  });

  errors.assertClean();
});

test('Admin import: dry run with row errors, map columns, save the mapping, check and apply', async ({
  page,
  request,
}) => {
  const errors = attachErrorCollector(page);
  const zones = await (await request.get(`${api}/price-zones`, { headers: asAdmin })).json();
  const zone: string = zones[0].code;
  const code1 = `E2E-${tag}-1`.toUpperCase();
  const code2 = `E2E-${tag}-2`.toUpperCase();
  // Column names that differ from the fields, so the columns must be mapped.
  const csv = (secondName: string) =>
    Buffer.from(
      `Klantnr;Naam;Prijszone;Stad\n${code1};Import Een ${tag};${zone};Gent\n${code2};${secondName};${zone};Brugge\n`,
      'utf8',
    );
  const steps = (n: number) => page.locator(`[data-target="admin-import-step-${n}"]`);

  await signInAsAdmin(page);
  await openSection(page, 'import');

  await test.step('upload a file and choose the entity', async () => {
    await page.locator('[data-target="admin-import-file"]').setInputFiles({
      name: 'customers-e2e.csv',
      mimeType: 'text/csv',
      buffer: csv(''),
    });
    await expect(page.locator('[data-target="admin-import-file-info"]')).toContainText('customers-e2e.csv');
    await page.locator('[data-target="admin-import-entity"]').selectOption('customers');
    await expect(page.locator('[data-target="admin-import-row-count"]')).toContainText('2 data rows');
    await expect(page.locator('[data-target="admin-import-preview"]')).toContainText(code2);
  });

  await test.step('map the columns: the key column is required', async () => {
    await expect(page.locator('[data-target="admin-import-key-missing"]')).toBeVisible();
    // The check step opens only once the mapping can be sent.
    await expect(page.locator('[data-target="admin-import-run-check"]')).toHaveCount(0);
    await page.locator('[data-target="admin-import-field-0"]').selectOption('code');
    await page.locator('[data-target="admin-import-field-1"]').selectOption('name');
    await page.locator('[data-target="admin-import-field-2"]').selectOption('price_zone_code');
    await page.locator('[data-target="admin-import-field-3"]').selectOption('city');
    await expect(page.locator('[data-target="admin-import-key-missing"]')).toHaveCount(0);
  });

  await test.step('save the mapping', async () => {
    await page.locator('[data-target="admin-import-save-mapping"]').click();
    await page.locator('[data-target="admin-import-mapping-name"]').fill(mappingName);
    await page.locator('[data-target="admin-import-mapping-name-ok"]').click();
    await expect(page.locator('[data-target="admin-import-notice"]')).toHaveText(`Mapping ${mappingName} saved`);
  });

  await test.step('the dry run reports the row without a name', async () => {
    await page.locator('[data-target="admin-import-run-check"]').click();
    const errorsBox = page.locator('[data-target="admin-import-check-errors"]');
    await expect(errorsBox).toContainText('1 problem found');
    await expect(errorsBox.locator('[data-target="admin-import-check-error-row"]')).toContainText('Row 3');
    await expect(page.locator('[data-target="admin-import-apply"]')).toBeDisabled();
  });

  await test.step('a corrected file takes the saved mapping and checks clean', async () => {
    await page.locator('[data-target="admin-import-file"]').setInputFiles({
      name: 'customers-e2e-fixed.csv',
      mimeType: 'text/csv',
      buffer: csv(`Import Twee ${tag}`),
    });
    await expect(page.locator('[data-target="admin-import-proposal"]')).toHaveText(
      `Columns taken from the saved mapping ${mappingName}.`,
    );
    await page.locator('[data-target="admin-import-run-check"]').click();
    await expect(page.locator('[data-target="admin-import-check-done"]')).toContainText('No problems found');
    await expect(page.locator('[data-target="admin-import-check-count-created"]')).toHaveText('2');
    await expect(steps(4)).toContainText('Done');
  });

  await test.step('apply after confirmation', async () => {
    await page.locator('[data-target="admin-import-apply"]').click();
    await expect(page.locator('[data-target="admin-import-apply-confirm-box"]')).toContainText(
      '2 will be created and 0 updated',
    );
    await page.locator('[data-target="admin-import-apply-confirm"]').click();
    await expect(page.locator('[data-target="admin-import-apply-done"]')).toHaveText('Import complete');
    await expect(page.locator('[data-target="admin-import-apply-count-created"]')).toHaveText('2');
    const res = await request.get(`${api}/customers?q=${encodeURIComponent(code2)}`, { headers: asAdmin });
    const found = (await res.json()).items.map((c: { code: string; name: string }) => [c.code, c.name]);
    expect(found).toContainEqual([code2, `Import Twee ${tag}`]);
  });

  await test.step('the history lists the runs', async () => {
    await page.locator('[data-target="admin-import-view-history"]').click();
    const job = page.locator('[data-target^="admin-import-job-"]').filter({ hasText: 'customers-e2e-fixed.csv' });
    await expect(job.filter({ hasText: 'Imported' })).toContainText('2 created, 0 updated, 0 unchanged');
    await expect(job.filter({ hasText: 'Check only' })).toContainText('2 to create');
  });

  errors.assertClean();
});

test('Admin import: translate a foreign payment-code column, check, save the mapping and see it again', async ({
  page,
  request,
}) => {
  const errors = attachErrorCollector(page);
  const zones = await (await request.get(`${api}/price-zones`, { headers: asAdmin })).json();
  const zone: string = zones[0].code;
  const code1 = `E2E-T-${tag}-1`.toUpperCase();
  const code2 = `E2E-T-${tag}-2`.toUpperCase();
  // Not a name that contains mappingName: the audit trail case below looks for that one alone.
  const name = `E2E terms ${tag}`;
  const file = {
    name: 'customers-terms-e2e.csv',
    mimeType: 'text/csv',
    buffer: Buffer.from(
      `Klantnr;Naam;Prijszone;Betaling\n${code1};Terms Een ${tag};${zone};NET30\n${code2};Terms Twee ${tag};${zone};NET60\n`,
      'utf8',
    ),
  };
  const button = page.locator('[data-target="admin-import-transform-3"]');
  const dialog = page.locator('[data-target="admin-import-transform"]');
  const check = () => page.locator('[data-target="admin-import-run-check"]').click();

  await signInAsAdmin(page);
  await openSection(page, 'import');

  await test.step('map the columns; the payment code is not a number of days yet', async () => {
    await page.locator('[data-target="admin-import-file"]').setInputFiles(file);
    await page.locator('[data-target="admin-import-entity"]').selectOption('customers');
    await expect(page.locator('[data-target="admin-import-row-count"]')).toContainText('2 data rows');
    await page.locator('[data-target="admin-import-field-0"]').selectOption('code');
    await page.locator('[data-target="admin-import-field-1"]').selectOption('name');
    await page.locator('[data-target="admin-import-field-2"]').selectOption('price_zone_code');
    await page.locator('[data-target="admin-import-field-3"]').selectOption('payment_terms_days');
    await expect(button).toHaveText('As is');
    await check();
    await expect(page.locator('[data-target="admin-import-check-errors"]')).toContainText('2 problems found');
  });

  await test.step('translate the codes with the values of the file', async () => {
    await button.click();
    await expect(dialog).toBeVisible();
    // The dialog opens on its first choice, not on the close button.
    await expect(dialog.locator('[data-target="admin-import-transform-kind"]')).toBeFocused();
    await dialog.locator('[data-target="admin-import-transform-kind"]').selectOption('translate');
    await dialog.locator('[data-target="admin-import-transform-load"]').click();
    const rows = dialog.locator('[data-target="admin-import-transform-row"]');
    await expect(rows).toHaveCount(2);
    await expect(rows.nth(0).locator('[data-target="admin-import-transform-from"]')).toHaveValue('NET30');
    await expect(rows.nth(0)).toContainText('1 row');
    // A row added by hand takes the focus; removing it leaves the focus on the row before it.
    await dialog.locator('[data-target="admin-import-transform-add"]').click();
    await expect(rows).toHaveCount(3);
    await expect(rows.nth(2).locator('[data-target="admin-import-transform-from"]')).toBeFocused();
    await rows.nth(2).locator('[data-target="admin-import-transform-row-remove"]').click();
    await expect(rows).toHaveCount(2);
    await expect(rows.nth(1).getByRole('button', { name: 'Remove NET60' })).toBeFocused();
    // The rows fit the dialog: nothing to scroll sideways.
    const body = page.locator('[data-target="admin-import-transform-body"]');
    expect(await body.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
    await rows.nth(0).locator('[data-target="admin-import-transform-to"]').fill('30');
    await rows.nth(1).locator('[data-target="admin-import-transform-to"]').fill('60');
    await dialog.locator('[data-target="admin-import-transform-save"]').click();
    await expect(dialog).toHaveCount(0);
    await expect(button).toHaveText('Translate (2)');
    // The earlier check was for other settings.
    await expect(page.locator('[data-target="admin-import-outdated"]')).toBeVisible();
  });

  await test.step('the check finds nothing wrong with the translated values', async () => {
    await check();
    await expect(page.locator('[data-target="admin-import-check-done"]')).toContainText('No problems found');
    await expect(page.locator('[data-target="admin-import-check-count-created"]')).toHaveText('2');
  });

  await test.step('save the mapping', async () => {
    await page.locator('[data-target="admin-import-save-mapping"]').click();
    await page.locator('[data-target="admin-import-mapping-name"]').fill(name);
    await page.locator('[data-target="admin-import-mapping-name-ok"]').click();
    await expect(page.locator('[data-target="admin-import-notice"]')).toHaveText(`Mapping ${name} saved`);
  });

  await test.step('after a reload the saved mapping brings the translation back', async () => {
    await reloadAndReturn(page, 'nav-admin', /\/app\/admin$/);
    await page.locator('[data-target="admin-section-import"]').click();
    await page.locator('[data-target="admin-import-file"]').setInputFiles(file);
    await page.locator('[data-target="admin-import-entity"]').selectOption('customers');
    await expect(page.locator('[data-target="admin-import-proposal"]')).toHaveText(
      `Columns taken from the saved mapping ${name}.`,
    );
    await expect(button).toHaveText('Translate (2)');
    await button.click();
    const rows = dialog.locator('[data-target="admin-import-transform-row"]');
    await expect(rows).toHaveCount(2);
    await expect(rows.nth(1).locator('[data-target="admin-import-transform-to"]')).toHaveValue('60');
    await dialog.locator('[data-target="admin-import-transform-cancel"]').click();
    await check();
    await expect(page.locator('[data-target="admin-import-check-done"]')).toContainText('No problems found');
  });

  errors.assertClean();
});

test('Admin import: read dates written day first, with a preview of the values of the file', async ({
  page,
  request,
}) => {
  const errors = attachErrorCollector(page);
  const zones = await (await request.get(`${api}/price-zones`, { headers: asAdmin })).json();
  const zone: string = zones[0].code;
  const products = await (await request.get(`${api}/products?limit=2`, { headers: asAdmin })).json();
  const [first, second]: string[] = products.items.map((p: { code: string }) => p.code);
  const file = {
    name: 'zone-prices-dates-e2e.csv',
    mimeType: 'text/csv',
    buffer: Buffer.from(
      `Artikel;Zone;Vanaf;Prijs\n${first};${zone};31/12/2031;12.50\n${second};${zone};01/02/2032;8.00\n`,
      'utf8',
    ),
  };
  const button = page.locator('[data-target="admin-import-transform-2"]');
  const dialog = page.locator('[data-target="admin-import-transform"]');
  const preview = dialog.locator('[data-target="admin-import-transform-preview"]');
  const pattern = dialog.locator('[data-target="admin-import-transform-pattern"]');
  const check = () => page.locator('[data-target="admin-import-run-check"]').click();

  await signInAsAdmin(page);
  await openSection(page, 'import');

  await test.step('as they are, the dates of the file are refused', async () => {
    await page.locator('[data-target="admin-import-file"]').setInputFiles(file);
    await page.locator('[data-target="admin-import-entity"]').selectOption('zone_prices');
    await expect(page.locator('[data-target="admin-import-row-count"]')).toContainText('2 data rows');
    await page.locator('[data-target="admin-import-field-0"]').selectOption('product_code');
    await page.locator('[data-target="admin-import-field-1"]').selectOption('zone');
    await page.locator('[data-target="admin-import-field-2"]').selectOption('valid_from');
    await page.locator('[data-target="admin-import-field-3"]').selectOption('unit_price');
    await expect(button).toHaveText('As is');
    await check();
    await expect(page.locator('[data-target="admin-import-check-errors"]')).toContainText('2 problems found');
  });

  await test.step('a date field opens on the date format, with the values of the file as preview', async () => {
    await button.click();
    await expect(dialog).toBeVisible();
    await expect(dialog.locator('[data-target="admin-import-transform-kind"]')).toHaveValue('date');
    await expect(dialog.locator('[data-target="admin-import-transform-date-hint"]')).toBeVisible();
    await expect(pattern).toHaveValue('DD/MM/YYYY');
    await expect(preview).toContainText('31/12/2031 → 2031-12-31');
    await expect(preview).toContainText('01/02/2032 → 2032-02-01');
  });

  await test.step('the preview follows the format, and says what it cannot read', async () => {
    await pattern.selectOption('MM/DD/YYYY');
    await expect(preview).toContainText('31/12/2031 → not recognised');
    await expect(preview).toContainText('01/02/2032 → 2032-01-02');
    await pattern.selectOption('custom');
    const custom = dialog.locator('[data-target="admin-import-transform-custom"]');
    await custom.fill('DD/MM');
    await expect(dialog.locator('[data-target="admin-import-transform-pattern-error"]')).toBeVisible();
    await expect(preview).toHaveCount(0);
    // A mistake in the format is said in the dialog when saving; nothing is sent.
    await dialog.locator('[data-target="admin-import-transform-save"]').click();
    await expect(dialog.locator('[data-target="admin-import-transform-error"]')).toBeVisible();
    await custom.fill('D/M/YYYY');
    await expect(preview).toContainText('01/02/2032 → 2032-02-01');
    await pattern.selectOption('DD/MM/YYYY');
    await expect(preview).toContainText('31/12/2031 → 2031-12-31');
    await dialog.locator('[data-target="admin-import-transform-save"]').click();
    await expect(dialog).toHaveCount(0);
    await expect(button).toHaveText('Date DD/MM/YYYY');
    await expect(button).toBeFocused();
    await expect(page.locator('[data-target="admin-import-outdated"]')).toBeVisible();
  });

  await test.step('the check now reads both dates', async () => {
    await check();
    await expect(page.locator('[data-target="admin-import-check-done"]')).toContainText('No problems found');
    await expect(page.locator('[data-target="admin-import-check-count-created"]')).toHaveText('2');
  });

  errors.assertClean();
});

test('Admin import: attach contacts to customers by the ids another system gave them', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const zones = await (await request.get(`${api}/price-zones`, { headers: asAdmin })).json();
  const zone: string = zones[0].code;
  const source = `oldsys-${tag}`;
  let onlySource = true;
  const code1 = `E2E-L-${tag}-1`.toUpperCase();
  const code2 = `E2E-L-${tag}-2`.toUpperCase();
  const mail1 = `anna.${tag}@example.test`;
  const mail2 = `bram.${tag}@example.test`;
  const button = page.locator('[data-target="admin-import-transform-2"]');
  const dialog = page.locator('[data-target="admin-import-transform"]');
  const entity = dialog.locator('[data-target="admin-import-transform-entity"]');
  const sourceInput = dialog.locator('[data-target="admin-import-transform-source"]');
  const check = () => page.locator('[data-target="admin-import-run-check"]').click();

  await test.step('two customers are imported with the ids of the other system', async () => {
    const upload = await request.post(`${api}/imports/files?filename=customers-ids-e2e.csv`, {
      headers: { ...asAdmin, 'content-type': 'application/octet-stream' },
      data: Buffer.from(
        `code;name;zone;old id\n${code1};Lookup Een ${tag};${zone};9001\n${code2};Lookup Twee ${tag};${zone};9002\n`,
        'utf8',
      ),
    });
    expect(upload.ok(), await upload.text()).toBeTruthy();
    const job = await request.post(`${api}/imports/jobs`, {
      headers: asAdmin,
      data: {
        file_id: (await upload.json()).id,
        entity: 'customers',
        dry_run: false,
        columns: [
          { column: 'code', field: 'code' },
          { column: 'name', field: 'name' },
          { column: 'zone', field: 'price_zone_code' },
          { column: 'old id', field: 'external_id' },
          { value: source, field: 'external_source' },
        ],
      },
    });
    expect(job.ok(), await job.text()).toBeTruthy();
    expect(await job.json()).toMatchObject({ status: 'done', created: 2 });
    const listed = await request.get(`${api}/external-refs/sources?entity=customers`, { headers: asAdmin });
    // Earlier runs against the same database leave their own sources behind.
    const inUse = await listed.json();
    expect(inUse).toEqual(expect.arrayContaining([{ source, count: 2 }]));
    onlySource = inUse.length === 1;
  });

  await signInAsAdmin(page);
  await openSection(page, 'import');

  await test.step('a contacts file names its customers by those ids', async () => {
    await page.locator('[data-target="admin-import-file"]').setInputFiles({
      name: 'contacts-ids-e2e.csv',
      mimeType: 'text/csv',
      buffer: Buffer.from(`Mail;Achternaam;Klant-id\n${mail1};Aerts ${tag};9002\n${mail2};Bos ${tag};9001\n`, 'utf8'),
    });
    await page.locator('[data-target="admin-import-entity"]').selectOption('contacts');
    await expect(page.locator('[data-target="admin-import-row-count"]')).toContainText('2 data rows');
    await page.locator('[data-target="admin-import-field-0"]').selectOption('email');
    await page.locator('[data-target="admin-import-field-1"]').selectOption('last_name');
    await page.locator('[data-target="admin-import-field-2"]').selectOption('customer_code');
    await expect(button).toHaveText('As is');
  });

  await test.step('the lookup offers the source in use and says when there is none', async () => {
    await button.click();
    await expect(dialog).toBeVisible();
    await dialog.locator('[data-target="admin-import-transform-kind"]').selectOption('lookup');
    // Nothing was imported with an id for products: one line says so, and nothing is filled in.
    await entity.selectOption('products');
    await expect(dialog.locator('[data-target="admin-import-transform-no-sources"]')).toBeVisible();
    await expect(sourceInput).toHaveValue('');
    // Without a source the dialog says what is missing and stays open.
    await dialog.locator('[data-target="admin-import-transform-save"]').click();
    await expect(dialog.locator('[data-target="admin-import-transform-error"]')).toBeVisible();
    // The customers' source is listed with its count and offered; when it is the only one in use
    // (a fresh database) it is filled in.
    await entity.selectOption('customers');
    if (onlySource) {
      await expect(sourceInput).toHaveValue(source);
    } else {
      await sourceInput.fill(source);
    }
    await expect(dialog.locator('[data-target="admin-import-transform-sources-in-use"]')).toContainText(
      `${source} (2)`,
    );
    await expect(dialog.locator('[data-target="admin-import-transform-no-sources"]')).toHaveCount(0);
    await expect(dialog.locator(`#admin-import-transform-sources option[value="${source}"]`)).toHaveCount(1);
    await expect(sourceInput).toHaveAttribute('list', 'admin-import-transform-sources');
    await dialog.locator('[data-target="admin-import-transform-save"]').click();
    await expect(dialog).toHaveCount(0);
    await expect(button).toHaveText('Look up Customers');
    await expect(button).toBeFocused();
  });

  await test.step('check and import', async () => {
    await check();
    await expect(page.locator('[data-target="admin-import-check-done"]')).toContainText('No problems found');
    await expect(page.locator('[data-target="admin-import-check-count-created"]')).toHaveText('2');
    await page.locator('[data-target="admin-import-apply"]').click();
    await page.locator('[data-target="admin-import-apply-confirm"]').click();
    await expect(page.locator('[data-target="admin-import-apply-done"]')).toHaveText('Import complete');
    await expect(page.locator('[data-target="admin-import-apply-count-created"]')).toHaveText('2');
  });

  await test.step('each contact belongs to the customer its id named', async () => {
    const contactsOf = async (code: string): Promise<string[]> => {
      const found = await (
        await request.get(`${api}/customers?q=${encodeURIComponent(code)}`, { headers: asAdmin })
      ).json();
      const customer = found.items.find((c: { code: string }) => c.code === code);
      const contacts = await (await request.get(`${api}/customers/${customer.id}/contacts`, { headers: asAdmin })).json();
      return contacts.map((c: { last_name: string }) => c.last_name);
    };
    expect(await contactsOf(code1)).toEqual([`Bos ${tag}`]);
    expect(await contactsOf(code2)).toEqual([`Aerts ${tag}`]);
  });

  errors.assertClean();
});

test('Admin additional fields: define a field, fill it on a customer and see it after a reload', async ({
  page,
  request,
}) => {
  const errors = attachErrorCollector(page);
  const key = `e2e_region_${tag}`;
  const label = `Service region ${tag}`;
  const input = page.locator(`#cf-customer-${key}`);

  await signInAsAdmin(page);

  await test.step('define a text field for customers', async () => {
    await openSection(page, 'custom-fields');
    await page.locator('[data-target="admin-cf-new"]').click();
    // Needs a key and a label before the server is asked.
    await page.locator('[data-target="admin-cf-save"]').click();
    await expect(page.locator('[data-target="admin-cf-editor-error"]')).toBeVisible();
    await page.locator('[data-target="admin-cf-key"]').fill(key);
    await page.locator('[data-target="admin-cf-label-en"]').fill(label);
    await page.locator('[data-target="admin-cf-save"]').click();
    await expect(page.locator('[data-target="admin-custom-fields-notice"]')).toHaveText('Saved');
    await expect(page.locator(`[data-target="admin-cf-${key}"]`)).toContainText(label);
  });

  const openCustomer = async () => {
    await openModule(page, 'nav-customers', /\/app\/customers$/);
    await page.locator('[data-target="customer-row-C0001"]').click();
    await expect(page.locator('[data-target="custom-fields-customer"]')).toBeVisible();
  };

  await test.step('set the value on an existing customer', async () => {
    await openCustomer();
    const save = page.locator('[data-target="custom-fields-save"]');
    await expect(page.getByLabel(label)).toBeVisible();
    await expect(save).toBeDisabled();
    await input.fill('North');
    await expect(save).toBeEnabled();
    await save.click();
    await expect(page.locator('[data-target="custom-fields-notice"]')).toBeVisible();
  });

  await test.step('after a reload the value is still there', async () => {
    await reloadAndReturn(page, 'nav-customers', /\/app\/customers$/);
    await page.locator('[data-target="customer-row-C0001"]').click();
    await expect(input).toHaveValue('North');
  });

  await test.step('the import wizard offers the field as cf_<key> and pairs the column', async () => {
    await openSection(page, 'import');
    await page.locator('[data-target="admin-import-file"]').setInputFiles({
      name: 'customers-cf.csv',
      mimeType: 'text/csv',
      buffer: Buffer.from(`code;${'cf_' + key}\nC0001;South\n`, 'utf8'),
    });
    await page.locator('[data-target="admin-import-entity"]').selectOption('customers');
    const field = page.locator('[data-target="admin-import-field-1"]');
    await expect(field).toHaveValue(`cf_${key}`);
    await expect(field.locator('option:checked')).toHaveText(`${label} (cf_${key})`);
    await expect(page.locator('[data-target="admin-import-unknown-custom"]')).toHaveCount(0);
  });

  // Checked here: the refused delete below is a 409, which some browsers also log to the console.
  errors.assertClean();

  await test.step('a key in use is deactivated, not deleted', async () => {
    await openSection(page, 'custom-fields');
    await page.locator(`[data-target="admin-cf-delete-${key}"]`).click();
    await page.locator('[data-target="admin-cf-delete-confirm"]').click();
    await expect(page.locator('[data-target="admin-custom-fields-error"]')).toContainText('deactivate it instead');
  });

  // The failed requests below are made on purpose (after the console check above).
  const failOnce = (match: (url: URL) => boolean) =>
    page.route(
      match,
      (route) =>
        route.fulfill({
          status: 500,
          contentType: 'application/json',
          body: JSON.stringify({ error: 'internal', message: 'unavailable' }),
        }),
      { times: 1 },
    );

  await test.step('values that cannot be loaded offer a retry', async () => {
    await failOnce((url) => url.pathname.includes('/api/v1/custom-fields/customer/'));
    await openCustomer();
    await expect(page.locator('[data-target="custom-fields-error"]')).toBeVisible();
    await expect(input).toHaveCount(0);
    await page.locator('[data-target="custom-fields-retry"]').click();
    await expect(input).toHaveValue('North');
    await expect(page.locator('[data-target="custom-fields-error"]')).toHaveCount(0);
  });

  await test.step('the import columns wait for the definitions; Retry stays reachable', async () => {
    await failOnce(
      (url) => url.pathname.endsWith('/api/v1/custom-field-definitions') && url.searchParams.get('entity') === 'customer',
    );
    await openSection(page, 'import');
    await page.locator('[data-target="admin-import-file"]').setInputFiles({
      name: 'customers-cf-retry.csv',
      mimeType: 'text/csv',
      buffer: Buffer.from(`code;${'cf_' + key}\nC0001;South\n`, 'utf8'),
    });
    await page.locator('[data-target="admin-import-entity"]').selectOption('customers');
    await expect(page.locator('[data-target="admin-import-definitions-error"]')).toBeVisible();
    await expect(page.locator('[data-target="admin-import-field-1"]')).toHaveCount(0);
    await expect(page.locator('[data-target="admin-import-run-check"]')).toHaveCount(0);
    await page.locator('[data-target="admin-import-definitions-retry"]').click();
    await expect(page.locator('[data-target="admin-import-field-1"]')).toHaveValue(`cf_${key}`);
    await expect(page.locator('[data-target="admin-import-definitions-error"]')).toHaveCount(0);
  });

  // Leave nothing behind for the specs that follow: clear the value, then delete the definition.
  const customers = await (await request.get(`${api}/customers?q=C0001`, { headers: asAdmin })).json();
  const id: string = customers.items.find((c: { code: string }) => c.code === 'C0001').id;
  const cleared = await request.put(`${api}/custom-fields/customer/${id}`, {
    headers: asAdmin,
    data: { values: { [key]: null } },
  });
  expect(cleared.ok()).toBeTruthy();
  const defs = await (await request.get(`${api}/custom-field-definitions?entity=customer`, { headers: asAdmin })).json();
  const def = defs.find((d: { key: string }) => d.key === key);
  const removed = await request.delete(`${api}/custom-field-definitions/${def.id}`, { headers: asAdmin });
  expect(removed.ok()).toBeTruthy();
});

test('Admin import: a language part inside a header, and an additional field made from an unpaired column', async ({
  page,
  request,
}) => {
  const errors = attachErrorCollector(page);
  const key = `legacy_colour_${tag}`;
  // Made-up headers: the language in the middle, a language written another way, a column without a target.
  const csv = Buffer.from(
    `code;ITEM_NAME_EN_OLD;ITEM_NAME_SP_OLD;LEGACY_COLOUR_${tag.toUpperCase()}\n` +
      `E2E-${tag}-A;Chair;Silla;red\nE2E-${tag}-B;Table;Mesa;red\nE2E-${tag}-C;Lamp;Lampara;blue\n`,
    'utf8',
  );

  await signInAsAdmin(page);
  await openSection(page, 'import');
  await page.locator('[data-target="admin-import-file"]').setInputFiles({
    name: 'items-e2e.csv',
    mimeType: 'text/csv',
    buffer: csv,
  });
  await page.locator('[data-target="admin-import-entity"]').selectOption('products');

  await test.step('the member a header names in the middle is offered first and paired', async () => {
    const named = page.locator('[data-target="admin-import-field-1"]');
    await expect(named).toHaveValue('name_en');
    await expect(page.locator('[data-target="admin-import-suggested-1"] option[value="name_en"]')).toHaveCount(1);
    // Not an ISO code: nothing is paired, but every company language is offered.
    const other = page.locator('[data-target="admin-import-field-2"]');
    await expect(other).toHaveValue('');
    await expect(other.locator('option[value="name_es"]')).toHaveCount(1);
    await other.selectOption('name_es');
    await expect(other).toHaveValue('name_es');
  });

  await test.step('an unpaired column gets a new additional field and is paired with it', async () => {
    const open = page.locator('[data-target="admin-import-new-field-3"]');
    await open.click();
    const dialog = page.locator('[data-target="admin-import-new-field"]');
    await expect(dialog).toBeVisible();
    const keyInput = dialog.locator('[data-target="admin-import-new-field-key"]');
    await expect(keyInput).toBeFocused();
    await expect(keyInput).toHaveValue(key);
    await expect(dialog.locator('[data-target="admin-import-new-field-label"]')).toHaveValue(
      `Legacy colour ${tag}`,
    );
    // Two values that repeat: a choice with those options.
    await expect(dialog.locator('[data-target="admin-import-new-field-kind"]')).toHaveValue('choice');
    await expect(dialog.locator('[data-target="admin-import-new-field-options"]')).toHaveValue('red\nblue');
    await dialog.locator('[data-target="admin-import-new-field-create"]').click();
    await expect(dialog).toHaveCount(0);
    const field = page.locator('[data-target="admin-import-field-3"]');
    await expect(field).toHaveValue(`cf_${key}`);
    await expect(field).toBeFocused();
    await expect(open).toHaveCount(0);
    await expect(page.locator('[data-target="admin-import-unknown-custom"]')).toHaveCount(0);
  });

  errors.assertClean();

  // Leave nothing behind: the definition holds no value yet.
  const defs = await (await request.get(`${api}/custom-field-definitions?entity=product`, { headers: asAdmin })).json();
  const def = defs.find((d: { key: string }) => d.key === key);
  expect(def.kind).toBe('choice');
  const removed = await request.delete(`${api}/custom-field-definitions/${def.id}`, { headers: asAdmin });
  expect(removed.ok()).toBeTruthy();
});

test('Admin audit trail: filter by record type and action', async ({ page }) => {
  const errors = attachErrorCollector(page);
  const events = page.locator('[data-target^="admin-audit-event-"]');

  await signInAsAdmin(page);
  await openSection(page, 'audit');
  await expect(events.first()).toBeVisible();

  await test.step('record type and action narrow the list', async () => {
    await page.locator('[data-target="admin-audit-entity"]').selectOption('import_mapping');
    await page.locator('[data-target="admin-audit-action"]').fill('created');
    await page.locator('[data-target="admin-audit-apply"]').click();
    const mine = events.filter({ hasText: mappingName });
    await expect(mine).toHaveCount(1);
    await expect(mine.locator('[data-target="admin-audit-event-action"]')).toHaveText('created');
    for (const entity of await events.locator('[data-target="admin-audit-event-entity"]').allTextContents()) {
      expect(entity).toContain('import_mapping');
    }
  });

  await test.step('a period without events shows nothing', async () => {
    await page.locator('[data-target="admin-audit-to"]').fill('2020-01-01');
    await expect(page.locator('[data-target="admin-audit-empty"]')).toBeVisible();
    await page.locator('[data-target="admin-audit-clear-dates"]').click();
    await expect(events.filter({ hasText: mappingName })).toHaveCount(1);
  });

  errors.assertClean();
});

for (const entity of ['contacts', 'suppliers'] as const) {
  test(`Admin import: preview and apply ${entity}`, async ({ page }) => {
    const id = unique('import').toLowerCase().replace(/[^a-z0-9-]/g, '-');
    const csv = entity === 'contacts'
      ? `email,customer_code,last_name\n${id}@example.com,C0001,Imported Contact\n`
      : `code,name,country\n${id},Imported Supplier,BE\n`;
    const control = (name: string) => page.locator(`[data-target="admin-import-${name}"]`);

    await signInAsAdmin(page);
    await openSection(page, 'import');
    await control('file').setInputFiles({
      name: `${entity}-e2e.csv`,
      mimeType: 'text/csv',
      buffer: Buffer.from(csv),
    });
    await control('entity').selectOption(entity);
    await control('run-check').click();
    await expect(control('check-count-created')).toHaveText('1');
    await control('apply').click();
    await control('apply-confirm').click();
    await expect(control('apply-count-created')).toHaveText('1');
  });
}
