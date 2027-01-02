import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

test('preview, save and export a report, then manage its schedule', async ({ page }) => {
  const errors = attachErrorCollector(page);
  const name = unique('Customer report');
  const scheduleName = unique('Customer schedule');
  await signInAsAdmin(page);
  await openModule(page, 'nav-reports', /\/app\/reports$/);
  await page.getByRole('link', { name: 'New report' }).click();
  await page.getByRole('textbox', { name: 'Name', exact: true }).fill(name);
  await page.getByRole('combobox', { name: 'Object', exact: true }).selectOption('customer');
  const columns = page.getByRole('group', { name: 'Columns', exact: true });
  await columns.getByRole('button', { name: 'Add row' }).click();
  await columns.getByRole('combobox', { name: 'Field', exact: true }).selectOption('customer.name');
  await columns.getByRole('textbox', { name: 'Heading', exact: true }).fill('Customer name');
  await page.getByRole('button', { name: 'Run preview' }).click();
  await expect(page.getByRole('columnheader', { name: 'Customer name', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Save report' }).click();
  await expect.poll(() => new URL(page.url()).pathname).toMatch(/^\/app\/reports\/[a-f0-9-]+$/);
  await expect(page.getByRole('heading', { name, exact: true })).toBeVisible();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Export ODS' }).click();
  const odsDownload = await download;
  expect(odsDownload.suggestedFilename()).toBe('report.ods');
  expect(await odsDownload.failure()).toBeNull();

  await page.getByRole('link', { name: 'Reports', exact: true }).last().click();
  await page.getByRole('link', { name: 'Schedules', exact: true }).click();
  await expect(page).toHaveURL(/\/app\/reports\/schedules$/);
  await page.getByRole('button', { name: 'New schedule' }).click();
  const create = page.getByRole('dialog', { name: 'New schedule' });
  await create.getByRole('textbox', { name: 'Name', exact: true }).fill(scheduleName);
  await create.getByRole('combobox', { name: 'Saved report' }).selectOption({ label: name });
  await create.getByRole('textbox', { name: 'Email addresses (comma separated)' }).fill('report-test@example.com');
  await create.getByRole('button', { name: 'Save', exact: true }).click();
  const row = page.getByRole('row').filter({ hasText: scheduleName });
  await expect(row).toBeVisible();
  await row.getByRole('button', { name: 'Test send' }).click();
  await page.getByRole('dialog', { name: 'Test send' }).getByRole('button', { name: 'Queue report' }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Queued 1 email' })).toBeVisible();
  await row.getByRole('button', { name: 'Delete', exact: true }).click();
  await page.getByRole('dialog', { name: 'Delete' }).getByRole('button', { name: 'Delete', exact: true }).click();
  await expect(row).toHaveCount(0);
  errors.assertClean();
});

test('the names follow the language of the interface, and the report being built stays', async ({ page, request }) => {
  const catalogue = `${api}/admin/translations/web/nl`;
  // A text of the company, on top of the Dutch texts of the web UI.
  const put = await request.put(catalogue, { headers: asAdmin, data: { entries: { 'shell.interface_language': 'Taal' } } });
  await expect(put).toBeOK();
  try {
    await signInAsAdmin(page);
    await openModule(page, 'nav-reports', /\/app\/reports$/);
    await page.getByRole('link', { name: 'New report' }).click();
    const name = page.getByRole('textbox', { name: 'Name', exact: true });
    await name.fill('Customers');
    const object = page.getByRole('combobox', { name: 'Object', exact: true });
    await object.selectOption({ label: 'Customers' });
    const columns = page.getByRole('group', { name: 'Columns', exact: true });
    await columns.getByRole('button', { name: 'Add row' }).click();
    const column = columns.getByRole('combobox', { name: 'Field', exact: true });
    await column.selectOption('customer.name');
    const sorting = page.getByRole('group', { name: 'Sorting', exact: true });
    await sorting.getByRole('button', { name: 'Add row' }).click();
    const sort = sorting.getByRole('combobox', { name: 'Sort column', exact: true });
    await sort.selectOption({ label: 'Customers · Name' });
    await page.getByRole('button', { name: 'Run preview' }).click();
    await expect(page.getByRole('columnheader', { name: 'Name', exact: true })).toBeVisible();

    await page.locator('[data-target="interface-language"]').selectOption('nl');
    await expect(object.locator('option:checked')).toHaveText('Klanten');
    await expect(column.locator('option:checked')).toHaveText('Klanten · Naam');
    await expect(sort.locator('option:checked')).toHaveText('Klanten · Naam');
    await expect(name).toHaveValue('Customers');
    await expect(page.getByRole('columnheader', { name: 'Name', exact: true })).toHaveCount(0);
    await page.getByRole('button', { name: 'Run preview' }).click();
    await expect(page.getByRole('columnheader', { name: 'Naam', exact: true })).toBeVisible();

    // A saved report is run again in the other language.
    await page.getByRole('button', { name: 'Save report' }).click();
    await expect(page.getByRole('heading', { name: 'Customers', exact: true })).toBeVisible();
    await expect(page.getByRole('columnheader', { name: 'Naam', exact: true })).toBeVisible();
    await page.locator('[data-target="interface-language"]').selectOption('en');
    await expect(page.getByRole('columnheader', { name: 'Name', exact: true })).toBeVisible();
  } finally {
    await request.delete(catalogue, { headers: asAdmin });
  }
});
