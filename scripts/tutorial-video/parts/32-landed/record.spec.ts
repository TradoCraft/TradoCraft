import { expect, test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, searchPick, seen, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 32: what the goods really cost', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const dialog = page.getByRole('alertdialog');
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const segment = (name: string) =>
    page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();
  await expectStep(page, 'landed', 'invoice');
  await railTo(page, 'Finance');
  await overviewTab(page);
  await segment('Supplier invoices');
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('invoice', async () => {
    await press('New supplier invoice');
    await searchPick(page, 'Supplier', 'TUT-SUP-A', /Voltaic/);
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-004');
    await typeInto(field(page, 'Description'), 'Transport');
    await typeInto(field(page, 'Quantity'), '1');
    await typeInto(field(page, 'Unit price'), '180');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'landed', 'approve');
  }, 1200);
  await r.beat('approve', async () => {
    await press('Approve');
    await page.waitForTimeout(600);
    await typeInto(dialog.getByRole('textbox').first(), 'transport of our order');
    await page.waitForTimeout(1000);
    await press('Approve despite mismatch');
    await expectStep(page, 'landed', 'choose');
  }, 1200);
  await r.beat('choose', async () => {
    await press('Spread over receipts');
    await page.waitForTimeout(1200);
    const receipts = dialog.getByRole('checkbox', { name: /^GR/ });
    await expect(receipts).toHaveCount(2);
    for (const receipt of await receipts.all()) {
      await receipt.click();
      await page.waitForTimeout(700);
    }
    await dialog.getByRole('checkbox', { name: 'Quantity', exact: true }).click();
    await page.waitForTimeout(1000);
    await press('Show the shares');
    await expectStep(page, 'landed', 'book');
  }, 1200);
  await r.beat('shares', async () => {
    await page.waitForTimeout(6000);
    await press('Spread over receipts');
    await expectStep(page, 'landed', 'result');
    await seen(page, 'Landed costs');
  }, 1200);
  await r.beat('result', async () => {
    await page.waitForTimeout(9000);
    await press('Next');
    await expectStep(page, 'landed', 'value');
  }, 1200);
  await r.beat('value', async () => {
    await railTo(page, 'Stock');
    await page.waitForTimeout(1500);
    await press('Stock value');
    await expectStep(page, 'landed', 'motor');
    await seen(page, 'Total value');
  }, 5000);
  await r.beat('motor', async () => {
    await page.waitForTimeout(5000);
    await page.getByRole('button', { name: /^MOT-3P-055/ }).click();
    await expectStep(page, 'landed', 'why');
  }, 1200);
  await r.beat('why', async () => {
    await page.waitForTimeout(9000);
    await press('Next');
    await expectStep(page, 'landed', 'done');
  }, 6000);
  await r.cut({ last: true });
});
