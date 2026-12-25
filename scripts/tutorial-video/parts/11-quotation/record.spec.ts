import { expect, test } from '@playwright/test';
import { expectStep, field, next, overviewTab, railTo, searchPick, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 11: the quotation', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'quotation', 'openQuotations');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('open', async () => {
    await railTo(page, 'Quotations');
    await overviewTab(page);
    await expectStep(page, 'quotation', 'create');
  }, 2500);
  await r.beat('create', async () => {
    await page.getByRole('button', { name: /New quotation/ }).click();
    await searchPick(page, 'Customer', 'Brightwheel', /Brightwheel/);
    await searchPick(page, 'Add product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
  }, 500);
  await r.beat('quantity', async () => {
    await typeInto(field(page, 'Quantity'), '8');
    await expect(page.getByText('11.600,00').first()).toBeVisible();
  }, 3500);
  // Off camera: the draft is saved once before the notes, as the tutorial asks.
  await page.getByRole('button', { name: 'Save draft' }).click();
  await expectStep(page, 'quotation', 'lead');
  await r.beat('notes', async () => {
    await typeInto(field(page, 'Notes'), 'Delivery about 3 weeks after order.');
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'quotation', 'send');
  }, 1500);
  await r.beat('send', async () => {
    await page.getByRole('button', { name: 'Mark as sent' }).click();
    await expectStep(page, 'quotation', 'pdf');
  }, 3000);
  await r.beat('sent', async () => {
    await next(page);
    await expectStep(page, 'quotation', 'done');
  }, 4000);
  await r.cut();
});
