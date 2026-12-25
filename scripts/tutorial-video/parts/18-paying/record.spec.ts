import { type Page, test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, searchPick, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const segment = (page: Page, name: string) =>
  page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();

test('chapter 18: paying suppliers', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'paying', 'account');
  await railTo(page, 'Finance');
  await overviewTab(page);
  await page.waitForTimeout(1000);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('account', async () => {
    await segment(page, 'Supplier bank accounts');
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'Add a bank account' }).click();
    await searchPick(page, 'Supplier', 'Voltaic', /Voltaic Drives/);
    await typeInto(field(page, 'IBAN'), 'DE89 3704 0044 0532 0130 00');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'paying', 'alone');
  }, 1500);
  await r.beat('alone', async () => {
    await segment(page, 'Settings');
    await page.waitForTimeout(1500);
    await page.getByRole('switch', { name: /^One person may pay alone/ }).click();
    await page.waitForTimeout(1200);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'paying', 'check');
  }, 1200);
  await r.beat('check', async () => {
    await segment(page, 'Supplier bank accounts');
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Confirm', exact: true }).click();
    await page.waitForTimeout(1500);
    await page.getByRole('alertdialog').getByRole('button', { name: 'Confirm', exact: true }).click();
    await expectStep(page, 'paying', 'prepare');
  }, 1000);
  await r.beat('prepare', async () => {
    await segment(page, 'Payment runs');
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'New payment run' }).click();
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: /^Invoices due by/ }).click();
    for (let i = 0; i < 2; i++) await page.getByRole('button', { name: 'Next month' }).click();
    await page.getByRole('button', { name: /^15, / }).click();
    await page.waitForTimeout(500);
    await page.getByRole('button', { name: 'OK', exact: true }).click();
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Prepare', exact: true }).click();
    await expectStep(page, 'paying', 'approve');
  }, 1500);
  await r.beat('approve', async () => {
    // The highlight dims the page: the transfer is read once the run is approved.
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'paying', 'file');
  }, 3000);
  await r.beat('file', async () => {
    await page.waitForTimeout(2500);
    await page.getByRole('button', { name: 'Make the file' }).click();
  }, 5500);
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await expectStep(page, 'paying', 'state');
  await r.beat('state', async () => {
    await segment(page, 'Supplier invoices');
    await page.waitForTimeout(1200);
    // The last step has no highlight, so the invoice can be read.
    await page.getByRole('button', { name: 'Next', exact: true }).click();
    await expectStep(page, 'paying', 'done');
  }, 5000);
  await r.cut();
});
