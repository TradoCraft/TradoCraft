import { expect, test } from '@playwright/test';
import { expectStep, field, next, overviewTab, railTo, searchPick, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 7: checking the invoices', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const dialog = page.getByRole('alertdialog');
  await expectStep(page, 'invoices', 'openOrder');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('order', async () => {
    await takeMeThere(page);
    await expectStep(page, 'invoices', 'create');
  }, 3500);
  await r.beat('create', async () => {
    await page.getByRole('button', { name: /Create supplier invoice/ }).click();
    await page.waitForTimeout(800);
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-001');
    await page.waitForTimeout(500);
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'invoices', 'match');
  }, 1000);
  await r.beat('match', async () => {}, 6000);
  await next(page);
  await expectStep(page, 'invoices', 'approve');
  await r.beat('approve', async () => {
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'invoices', 'second');
  }, 1800);
  await r.beat('second', async () => {
    await railTo(page, 'Finance');
    await overviewTab(page);
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: /New supplier invoice|New invoice/ }).first().click();
  }, 1200);
  // Off camera: the supplier and the number, which work as before.
  await searchPick(page, 'Supplier', 'TUT-SUP-A', /Voltaic Drives/);
  await typeInto(field(page, 'Invoice number'), 'TUT-INV-002');
  await typeInto(field(page, 'Description'), 'Motors');
  await r.beat('lines', async () => {
    await typeInto(field(page, 'Quantity'), '10');
    await typeInto(field(page, 'Unit price'), '150');
  }, 1500);
  await page.getByRole('button', { name: 'Save' }).click();
  await expectStep(page, 'invoices', 'mismatch');
  await r.beat('mismatch', async () => {}, 5000);
  await next(page);
  await expectStep(page, 'invoices', 'dispute');
  await r.beat('dispute', async () => {
    await page.getByRole('button', { name: 'Dispute' }).click();
    await typeInto(dialog.getByRole('textbox').first(), 'price does not match');
    await page.waitForTimeout(500);
    await dialog.getByRole('button', { name: 'Dispute' }).click();
    await expectStep(page, 'invoices', 'tolerances');
  }, 1500);
  await r.beat('tolerances', async () => {
    await railTo(page, 'Finance');
    await overviewTab(page);
    await page.getByRole('button', { name: 'Settings' }).click();
  }, 4500);
  await next(page);
  await expectStep(page, 'invoices', 'done');
  await r.beat('paid', async () => {
    await page.getByRole('button', { name: 'TUT-INV-001', exact: true }).first().click();
    await expect(page.getByText('approved').first()).toBeVisible();
  }, 5000);
  await r.cut();
});
