import { expect, type Page, test } from '@playwright/test';
import { expectStep, next, overviewTab, railTo } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const segment = (page: Page, name: string) =>
  page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();

test('chapter 45: who still has to pay', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
  const beta = () => page.getByRole('cell', { name: 'Bêta Industrie SA' }).first();
  await expectStep(page, 'late', 'old');
  // Off camera: the tab may still show what an earlier chapter opened.
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1000);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('old', async () => {
    await page.waitForTimeout(1500);
    await button('Enter the old invoices').click();
    await expectStep(page, 'late', 'aged');
  }, 1500);
  await r.beat('aged', async () => {
    await segment(page, 'Aged balances');
    await expectStep(page, 'late', 'read');
    await expect(beta()).toBeVisible();
  }, 6000);
  await r.beat('minus', async () => {}, 5000);
  await next(page);
  await expectStep(page, 'late', 'pdf');
  await r.beat('pdf', async () => {
    await beta().click();
    await page.waitForTimeout(2500);
    await button('Statement as PDF').click();
    await expectStep(page, 'late', 'mail');
    // Until the browser's own note about the download is gone.
  }, 6500);
  await r.beat('mail', async () => {
    await button('Mail the statement').click();
    await page.waitForTimeout(2500);
    await button('Send').click();
    await expectStep(page, 'late', 'pays');
  }, 2000);
  await r.beat('pays', async () => {
    await button('Close').click();
    await page.waitForTimeout(1000);
    await button('Receive the payment').click();
    await expectStep(page, 'late', 'book');
  }, 1500);
  await r.beat('book', async () => {
    await segment(page, 'Bank');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: /BE68539007547034/ }).first().click();
    await page.waitForTimeout(6000);
    await button('Confirm').click();
    await expectStep(page, 'late', 'again');
  }, 1500);
  await r.beat('again', async () => {
    await segment(page, 'Aged balances');
    await expectStep(page, 'late', 'done');
  }, 5000);
  await r.cut({ last: true });
});
