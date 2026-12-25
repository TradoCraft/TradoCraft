import { test } from '@playwright/test';
import { choose, expectStep, railTo, searchPick, takeMeThere } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 15: delivering and invoicing', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'delivering', 'openOrder');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('reserve', async () => {
    await takeMeThere(page);
    await expectStep(page, 'delivering', 'reserve');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Reserve', exact: true }).click();
    await expectStep(page, 'delivering', 'plan');
  }, 1500);
  await r.beat('plan', async () => {
    await page.getByRole('button', { name: 'New delivery' }).click();
    await expectStep(page, 'delivering', 'ship');
  }, 3000);
  await r.beat('ship', async () => {
    await page.getByRole('button', { name: 'Ship', exact: true }).click();
    await expectStep(page, 'delivering', 'turnover');
  }, 2500);
  await r.beat('turnover', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: 'Edit', exact: true }).click();
    await page.waitForTimeout(1500);
    await choose(page, /^Counts toward rebate turnover/, 'Yes');
    await page.waitForTimeout(700);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'delivering', 'draft');
  }, 1000);
  await r.beat('draft', async () => {
    await railTo(page, 'Finance');
    await page.getByRole('radio', { name: 'Customer invoices', exact: true }).or(page.getByRole('button', { name: 'Customer invoices', exact: true })).first().click();
    await page.getByRole('button', { name: 'New customer invoice' }).click();
    await searchPick(page, 'Shipped delivery', 'Brightwheel', /Brightwheel/);
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'delivering', 'post');
  }, 1000);
  await r.beat('post', async () => {
    await page.getByRole('button', { name: /Brightwheel/ }).first().click();
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Post document' }).click();
    await expectStep(page, 'delivering', 'done');
  }, 3500);
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await r.cut();
});
