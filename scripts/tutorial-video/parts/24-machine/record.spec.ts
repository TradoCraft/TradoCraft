import { test } from '@playwright/test';
import { choose, expectStep, field, overviewTab, pickAccount, pickLaterMonth, railTo, searchPick, seen, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 24: a machine of your own', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const dialog = page.getByRole('alertdialog');
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const segment = (name: string) =>
    page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();
  await expectStep(page, 'assets', 'category');
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('category', async () => {
    await segment('Fixed assets');
    await page.waitForTimeout(1200);
    await press('Asset categories');
    await page.waitForTimeout(800);
    await press('New category');
    await typeInto(field(page, 'Name'), 'Machines');
    await pickAccount(page, 'Asset account', '1500');
    await pickAccount(page, 'Account of what was depreciated', '1510');
    await pickAccount(page, 'Expense account', '6100');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'assets', 'invoice');
  }, 1200);
  await press('Close');
  await r.beat('invoice', async () => {
    await railTo(page, 'Finance');
    await overviewTab(page);
    await segment('Supplier invoices');
    await page.waitForTimeout(800);
    await press('New supplier invoice');
    await searchPick(page, 'Supplier', 'TUT-SUP-B', /Ironbridge/);
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-003');
    await typeInto(field(page, 'Description'), 'Assembly machine');
    await typeInto(field(page, 'Quantity'), '1');
    await typeInto(field(page, 'Unit price'), '12000');
    await choose(page, 'Follows the product', 'Investment goods');
    await page.waitForTimeout(1200);
    await press('Save');
    await expectStep(page, 'assets', 'approve');
  }, 1200);
  await r.beat('approve', async () => {
    await press('Approve');
    await page.waitForTimeout(800);
    await typeInto(dialog.getByRole('textbox').first(), 'machine agreed with Ironbridge');
    await page.waitForTimeout(1200);
    await press('Approve despite mismatch');
    await expectStep(page, 'assets', 'create');
  }, 1500);
  await r.beat('create', async () => {
    await press('Create asset');
    await choose(page, /^Category/, 'Machines');
    await page.waitForTimeout(1000);
    await press('Create asset');
    await expectStep(page, 'assets', 'activate');
  }, 1200);
  await r.beat('activate', async () => {
    await page.waitForTimeout(1500);
    await press('Activate');
    await page.waitForTimeout(1200);
    await press('Activate');
    await expectStep(page, 'assets', 'plan');
    await seen(page, '11.800');
  }, 4000);
  await press('Next');
  await expectStep(page, 'assets', 'month');
  await r.beat('month', async () => {
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment('Fixed assets');
    await page.waitForTimeout(800);
    await press('Depreciation');
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: /^Through/ }).click();
    await pickLaterMonth(page, 1, -new Date().getUTCDate());
    await press('OK');
    await page.waitForTimeout(1500);
    await press('Post');
    await expectStep(page, 'assets', 'profit');
  }, 1500);
  await press('Close');
  await r.beat('read', async () => {
    await segment('Financial reports');
    await expectStep(page, 'assets', 'read');
    await seen(page, '6100');
    await page.waitForTimeout(4500);
    await press('Next');
    await expectStep(page, 'assets', 'done');
  }, 3000);
  await r.cut();
});
