import { test } from '@playwright/test';
import { choose, expectStep, overviewTab, railTo, seen } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 30: the VAT return', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const either = (name: string) =>
    page.getByRole('checkbox', { name }).or(page.getByRole('radio', { name })).or(page.getByRole('button', { name })).first().click();
  const month = new RegExp(`^${new Date().getMonth() + 1} \\(`);
  await expectStep(page, 'vat', 'open');
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await either('Financial reports');
    await page.waitForTimeout(1500);
    await either('VAT return (Belgium)');
    await expectStep(page, 'vat', 'month');
  }, 3000);
  await r.beat('month', async () => {
    await choose(page, /^From period/, month);
    await page.waitForTimeout(800);
    await choose(page, /^To period/, month);
    await expectStep(page, 'vat', 'sales');
  }, 2500);
  await r.beat('sales', async () => {
    await page.waitForTimeout(5500);
    await press('Next');
    await expectStep(page, 'vat', 'behind');
  }, 800);
  await r.beat('behind', async () => {
    await page.getByRole('cell', { name: '59', exact: true }).click();
    await expectStep(page, 'vat', 'result');
    await seen(page, 'TUT-INV-003');
  }, 4000);
  await r.beat('result', async () => {
    await press('Close');
    await page.waitForTimeout(7000);
    await press('Next');
    await expectStep(page, 'vat', 'clients');
  }, 800);
  await r.beat('clients', async () => {
    await either('Client listing (Belgium)');
    await page.waitForTimeout(1500);
    await choose(page, /^Calendar year/, String(new Date().getFullYear()));
    await expectStep(page, 'vat', 'listing');
    await seen(page, 'BE0123456749');
    await page.waitForTimeout(4000);
    await press('Next');
    await expectStep(page, 'vat', 'done');
  }, 10000);
  await r.cut({ last: true });
});
