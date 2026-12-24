import { expect, test } from '@playwright/test';
import { choose, expectStep, field, next, overviewTab, railTo, searchPick, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 12: a change, an order and production', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const dialog = page.getByRole('alertdialog');
  await expectStep(page, 'change', 'mail3');
  // Off camera: the ticket, so that the film shows where her e-mail lands.
  await railTo(page, 'Helpdesk');
  await overviewTab(page);
  await page.getByRole('button', { name: 'All', exact: true }).click();
  await page.waitForTimeout(1500);
  await page.getByRole('button', { name: /CONV-BELT-1M/ }).first().click();
  await page.waitForTimeout(2000);
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('mail', async () => {
    await page.getByRole('button', { name: 'Simulate customer e-mail' }).click();
    await expectStep(page, 'change', 'openQuote');
  }, 2500);
  await r.beat('revise', async () => {
    await takeMeThere(page);
    await expectStep(page, 'change', 'revise');
    await page.getByRole('button', { name: 'New revision' }).click();
    await page.waitForTimeout(900);
    await page.getByRole('button', { name: 'Keep agreed prices' }).click();
    await expectStep(page, 'change', 'edit');
  }, 500);
  await r.beat('edit', async () => {
    await typeInto(field(page, 'Quantity'), '10');
    await expect(page.getByText('14.500,00').first()).toBeVisible();
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'change', 'send');
  }, 1000);
  await r.beat('accept', async () => {
    await page.getByRole('button', { name: 'Mark as sent' }).click();
    await expectStep(page, 'change', 'accept');
    await page.waitForTimeout(700);
    await page.getByRole('button', { name: 'Accepted' }).click();
    await expectStep(page, 'change', 'convert');
  }, 1000);
  await r.beat('convert', async () => {
    await page.getByRole('button', { name: 'Convert to order' }).click();
    await typeInto(field(page, 'Customer reference'), 'TUT-PO-1');
    await dialog.getByRole('button', { name: 'OK' }).click();
    await expectStep(page, 'change', 'sendOrder');
  }, 1800);
  await r.beat('confirm', async () => {
    await page.getByRole('button', { name: /Send order confirmation/ }).click();
    await page.waitForTimeout(700);
    await dialog.getByRole('button', { name: 'Send' }).click();
    await expectStep(page, 'change', 'confirm');
    await page.getByRole('button', { name: 'Confirm on behalf of customer' }).click();
    await typeInto(dialog.getByRole('textbox').first(), 'confirmed by e-mail');
    await dialog.getByRole('button', { name: 'OK' }).click();
    await expectStep(page, 'change', 'release');
  }, 800);
  await r.beat('release', async () => {
    await railTo(page, 'Production');
    await overviewTab(page);
    await page.getByRole('button', { name: 'To release' }).click();
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Release to production' }).first().click();
    await expectStep(page, 'change', 'start');
  }, 1000);
  await r.beat('build', async () => {
    await page.getByRole('button', { name: 'Start', exact: true }).click();
    await expectStep(page, 'change', 'complete');
    await page.getByRole('button', { name: 'Complete', exact: true }).click();
    await choose(page, /^Put into/, /MAIN/);
    await dialog.getByRole('button', { name: 'Complete' }).click();
    await expectStep(page, 'change', 'ready');
  }, 1200);
  // Off camera: the explanation-only step, the way back to the production list and the product search.
  await next(page);
  await expectStep(page, 'change', 'stock');
  await railTo(page, 'Production');
  await overviewTab(page);
  await page.getByRole('button', { name: /Build for stock/ }).click();
  await searchPick(page, 'Product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
  await r.beat('extra', async () => {
    await typeInto(field(page, 'Quantity'), '4');
    await page.waitForTimeout(1200);
    await page.getByRole('button', { name: 'Release to production' }).click();
    await expectStep(page, 'change', 'done');
  }, 4000);
  await r.cut();
});
