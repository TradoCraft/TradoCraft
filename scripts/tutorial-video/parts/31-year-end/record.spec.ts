import { test } from '@playwright/test';
import { expectStep, overviewTab, railTo, seen } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 31: closing the year', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const segment = (name: string) =>
    page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();
  await expectStep(page, 'yearEnd', 'open');
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await segment('Fiscal years');
    await expectStep(page, 'yearEnd', 'next');
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: /^20\d\d · Open/ }).click();
  }, 2500);
  // Closed again, so that the button for the next step is in view.
  await page.getByRole('button', { name: /^20\d\d · Open/ }).click();
  await r.beat('next', async () => {
    await press('New fiscal year');
    await page.waitForTimeout(1800);
    await press('OK');
    await expectStep(page, 'yearEnd', 'official');
  }, 2000);
  await r.beat('official', async () => {
    await page.getByRole('switch', { name: /TradoCraft is our official ledger/ }).click();
    await page.waitForTimeout(2000);
    await press('Save');
    await expectStep(page, 'yearEnd', 'close');
  }, 1500);
  await r.beat('close', async () => {
    // The newest year is first; the one of the story is below it.
    await page.getByRole('button', { name: /^20\d\d · Open/ }).last().click();
    await page.waitForTimeout(1500);
    await press('Close the year');
    await expectStep(page, 'yearEnd', 'result');
    await seen(page, 'Retained earnings');
  }, 1500);
  await r.beat('result', async () => {
    await page.waitForTimeout(12000);
    await press('Cancel');
    await page.waitForTimeout(800);
    await press('Next');
    await expectStep(page, 'yearEnd', 'done');
  }, 10000);
  await r.cut({ last: true });
});
