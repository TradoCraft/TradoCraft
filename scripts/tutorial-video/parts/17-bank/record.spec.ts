import { type Page, test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const segment = (page: Page, name: string) =>
  page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();

test('chapter 17: getting paid', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'bank', 'account');
  // Off camera: the entry of the last chapter is still open.
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1000);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('account', async () => {
    await segment(page, 'Bank');
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'Bank accounts' }).click();
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'New bank account' }).click();
    await typeInto(field(page, 'IBAN'), 'BE68 5390 0754 7034');
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'bank', 'statement');
  }, 1000);
  await r.beat('statement', async () => {
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    await page.waitForTimeout(2000);
    await page.getByRole('button', { name: 'Simulate bank statement' }).click();
    await expectStep(page, 'bank', 'confirm');
  }, 2000);
  await r.beat('open', async () => {
    await page.getByRole('button', { name: /BE68539007547034/ }).first().click();
  }, 5000);
  await r.beat('confirm', async () => {
    await page.getByRole('button', { name: 'Confirm 1 certain' }).click();
    await expectStep(page, 'bank', 'paid');
  }, 2500);
  await r.beat('paid', async () => {
    await railTo(page, 'Finance');
    await segment(page, 'Customer invoices');
  }, 4500);
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await expectStep(page, 'bank', 'done');
  await r.cut({ last: true });
});
