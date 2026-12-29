import { expect, test } from '@playwright/test';
import { choose, expectStep, field, overviewTab, railTo, searchPick, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 35: on its way', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const dialog = page.getByRole('alertdialog');
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const confirm = (name: string) => dialog.getByRole('button', { name, exact: true }).click();
  await expectStep(page, 'transfer', 'create');
  await railTo(page, 'Stock');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('create', async () => {
    await press('Transfers between warehouses');
    await page.waitForTimeout(1500);
    await press('New transfer');
    await choose(page, /^From/, /^MAIN · /);
    await choose(page, /^To/, /^TUT · /);
    await page.waitForTimeout(1000);
    await confirm('New transfer');
    await expectStep(page, 'transfer', 'goods');
  }, 1500);
  await r.beat('goods', async () => {
    await press('Add goods');
    await searchPick(page, 'Product', 'MOT-3P-055', /MOT-3P-055/);
    await choose(page, /^Taken from/, /^MAIN\/MAIN · /);
    await typeInto(field(page, 'Quantity'), '6');
    await page.waitForTimeout(1000);
    await confirm('Add goods');
    await expectStep(page, 'transfer', 'send');
  }, 1500);
  await r.beat('send', async () => {
    await press('Send');
    await page.waitForTimeout(1800);
    await confirm('Send');
    await expectStep(page, 'transfer', 'underway');
  }, 1500);
  await r.beat('underway', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(6000);
    await press('Next');
    await expectStep(page, 'transfer', 'part');
  }, 800);
  await r.beat('part', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1500);
    await typeInto(page.getByRole('textbox', { name: /Quantity$/ }), '5');
    await choose(page, /^Received in/, /^MAIN · /);
    await page.waitForTimeout(1000);
    await press('Receive');
    await expectStep(page, 'transfer', 'rest');
  }, 2000);
  await r.beat('rest', async () => {
    await press('Everything arrived');
    await page.waitForTimeout(1500);
    await press('Receive');
    await expectStep(page, 'transfer', 'stock');
  }, 2000);
  await r.beat('stock', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(6000);
    await press('Next');
    await expectStep(page, 'transfer', 'done');
  }, 6000);
  await r.cut({ last: true });
});
