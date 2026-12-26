import { test, type Page } from '@playwright/test';
import { choose, expectStep, field, overviewTab, pickAccount, railTo, searchPick, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const reportChip = (page: Page, name: string) =>
  page.getByRole('checkbox', { name }).or(page.getByRole('radio', { name })).or(page.getByRole('button', { name })).first().click();

test('chapter 25: a plan for the money', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const segment = (name: string) =>
    page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();
  const line = async (code: string, amount: string, centre = false) => {
    await press('Add a line');
    await pickAccount(page, 'Account', code);
    if (centre) await choose(page, /^Cost centre/, 'WORK Workshop');
    await typeInto(field(page, 'Amount of the year'), amount);
    await page.waitForTimeout(900);
    await press('Save');
  };
  const approve = async () => {
    await press('Approve');
    await page.waitForTimeout(900);
    await press('Approve');
  };
  await expectStep(page, 'budgets', 'centre');
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('centre', async () => {
    await segment('Cost centres');
    await page.waitForTimeout(800);
    await press('New cost centre or project');
    await choose(page, /^Type/, 'Cost centre');
    await typeInto(field(page, 'Code'), 'WORK');
    await typeInto(field(page, 'Name'), 'Workshop');
    await page.waitForTimeout(800);
    await press('Save');
    await expectStep(page, 'budgets', 'budget');
  }, 1000);
  await r.beat('budget', async () => {
    await segment('Budgets');
    await page.waitForTimeout(600);
    await press('New budget');
    await typeInto(field(page, 'Name'), 'Plan');
    await page.waitForTimeout(800);
    await press('Save');
    await expectStep(page, 'budgets', 'year');
  }, 1000);
  await r.beat('lines', async () => {
    await line('6100', '2400');
    await expectStep(page, 'budgets', 'workshop');
    await line('6000', '500', true);
    await expectStep(page, 'budgets', 'approve');
    await page.waitForTimeout(1200);
    await approve();
    await expectStep(page, 'budgets', 'compare');
  }, 1000);
  await r.beat('compare', async () => {
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment('Financial reports');
    await reportChip(page, 'Budget against actual');
    await expectStep(page, 'budgets', 'read');
    await seen(page, '-2.200');
  }, 6000);
  await press('Next');
  await expectStep(page, 'budgets', 'order');
  await r.beat('order', async () => {
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await segment('Purchase orders');
    await press('New purchase order');
    await searchPick(page, 'Supplier', 'Ironbridge', /Ironbridge/);
    await choose(page, /^Cost centre/, 'WORK Workshop');
    await typeInto(field(page, 'Quantity').last(), '15');
    await seen(page, '690');
    await page.waitForTimeout(1500);
  }, 500);
  await r.beat('warning', async () => {
    await press('Save');
    await expectStep(page, 'budgets', 'warning');
    await seen(page, 'over its budget');
  }, 7000);
  await press('Next');
  await expectStep(page, 'budgets', 'copy');
  await r.beat('copy', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(800);
    await press('Copy');
    await typeInto(field(page, 'Name'), 'Plan 2');
    await page.waitForTimeout(800);
    await press('Save');
    await expectStep(page, 'budgets', 'raise');
  }, 1000);
  await r.beat('raise', async () => {
    await page.getByRole('cell', { name: 'Workshop' }).last().click();
    await page.waitForTimeout(1200);
    await segment('Per year');
    await typeInto(field(page, 'Amount of the year'), '1000');
    await page.waitForTimeout(800);
    await press('Save');
    await expectStep(page, 'budgets', 'again');
    await page.waitForTimeout(1000);
    await approve();
    await expectStep(page, 'budgets', 'buy');
  }, 1000);
  await r.beat('buy', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1200);
    await press('Approve');
    await expectStep(page, 'budgets', 'done');
  }, 8000);
  await r.cut({ last: true });
});
