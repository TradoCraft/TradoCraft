import { test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, seen, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 29: saying sorry with a credit note', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string | RegExp) => page.getByRole('button', { name, exact: true });
  const segment = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await expectStep(page, 'credit', 'open');
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await railTo(page, 'Finance');
    await overviewTab(page);
    await segment('Customer invoices');
    await page.waitForTimeout(1500);
    await button(/^INV-.*Brightwheel/).click();
    await expectStep(page, 'credit', 'draft');
  }, 1500);
  await r.beat('draft', async () => {
    await button('New credit note').click();
    await typeInto(field(page, 'Credit reason'), 'One day without the conveyor');
    await typeInto(page.getByRole('textbox', { name: /\(pcs\)$/ }), '1');
    await typeInto(page.getByRole('textbox', { name: /^Excluding VAT/ }), '200');
    await page.waitForTimeout(1500);
    await button('Save draft').click();
    await expectStep(page, 'credit', 'post');
  }, 1000);
  await r.beat('post', async () => {
    await button('Close').click();
    await page.waitForTimeout(800);
    await button(/^Draft · Brightwheel/).click();
    await page.waitForTimeout(1500);
    await button('Post document').click();
    await expectStep(page, 'credit', 'owed');
  }, 2000);
  await r.beat('owed', async () => {
    await button('Close').click();
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment('Aged balances');
    await expectStep(page, 'credit', 'settle');
    await seen(page, '-200');
  }, 3000);
  await r.beat('settle', async () => {
    await page.waitForTimeout(3500);
    await button('Next').click();
    await expectStep(page, 'credit', 'done');
  }, 10000);
  await r.cut();
});
