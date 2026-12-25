import { type Page, test } from '@playwright/test';
import { expectStep, overviewTab, railTo } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const segment = (page: Page, name: string) =>
  page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();
const reportChip = (page: Page, name: string) =>
  page.getByRole('checkbox', { name }).or(page.getByRole('radio', { name })).or(page.getByRole('button', { name })).first().click();

test('chapter 19: reading the figures', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const next = () => page.getByRole('button', { name: 'Next', exact: true }).click();
  await expectStep(page, 'figures', 'profit');
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1000);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('profit', async () => {
    await segment(page, 'Financial reports');
    await expectStep(page, 'figures', 'margin');
  }, 9000);
  await next();
  await expectStep(page, 'figures', 'behind');
  await r.beat('behind', async () => {
    await page.getByRole('cell', { name: /^5000/ }).first().click();
    await expectStep(page, 'figures', 'balance');
  }, 4500);
  await r.beat('balance', async () => {
    await page.getByRole('button', { name: 'Back', exact: true }).first().click();
    await page.waitForTimeout(800);
    await reportChip(page, 'Balance sheet');
    await expectStep(page, 'figures', 'sides');
  }, 9000);
  await next();
  await expectStep(page, 'figures', 'cash');
  await r.beat('cash', async () => {
    await page.waitForTimeout(800);
    await reportChip(page, 'Cash flow');
    await expectStep(page, 'figures', 'moved');
  }, 9000);
  await next();
  await expectStep(page, 'figures', 'aged');
  await r.beat('aged', async () => {
    await segment(page, 'Aged balances');
    await page.waitForTimeout(1200);
    await segment(page, 'Suppliers');
    await expectStep(page, 'figures', 'done');
  }, 5000);
  await r.cut({ last: true });
});
