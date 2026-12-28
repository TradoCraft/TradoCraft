import { expect, test } from '@playwright/test';
import { choose, expectStep, field, overviewTab, railTo, scan, searchPick, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 33: where do the goods go', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const dialog = page.getByRole('alertdialog');
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const stock = async (button: string) => {
    await railTo(page, 'Stock');
    await overviewTab(page);
    await page.waitForTimeout(800);
    await press(button);
  };
  await expectStep(page, 'putAway', 'places');
  await railTo(page, 'Stock');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('places', async () => {
    await press('Warehouses');
    await page.waitForTimeout(1500);
    for (const code of ['IN', 'M-01']) {
      await page.getByRole('button', { name: 'New location', exact: true }).first().click();
      await typeInto(field(page, 'Code'), code);
      await page.waitForTimeout(800);
      await press('OK');
      await expect(dialog).toBeHidden();
      await page.waitForTimeout(800);
    }
    await expectStep(page, 'putAway', 'receiving');
  }, 1200);
  await r.beat('receiving', async () => {
    await page.getByRole('button', { name: /^IN\b/ }).click();
    await page.waitForTimeout(1000);
    await choose(page, /^Type/, 'Receiving');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'putAway', 'rule');
  }, 1200);
  await r.beat('rule', async () => {
    await stock('Put away');
    await page.waitForTimeout(800);
    await press('Put-away rules');
    await page.waitForTimeout(800);
    await press('New rule');
    await choose(page, /^For/, 'Product');
    await searchPick(page, 'Product', 'MOT-3P-055', /MOT-3P-055/);
    await choose(page, /^To/, 'M-01');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'putAway', 'receive');
  }, 1200);
  await r.beat('receive', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1200);
    await press('Receive goods');
    await expect(dialog.getByRole('button', { name: /MAIN\/IN/ })).toBeVisible();
    await page.waitForTimeout(3500);
    await press('Receive goods');
    await expectStep(page, 'putAway', 'list');
  }, 1200);
  await r.beat('list', async () => {
    await stock('Put away');
    await expectStep(page, 'putAway', 'goods');
    await seen(page, 'MAIN/IN → MAIN/M-01');
  }, 3500);
  await r.beat('goods', async () => {
    await scan(page, 'Scan the goods', 'MOT-3P-055');
    await expectStep(page, 'putAway', 'rack');
  }, 3000);
  await r.beat('rack', async () => {
    await scan(page, 'Scan location MAIN/M-01', 'MAIN-M-01');
    await expectStep(page, 'putAway', 'stock');
  }, 3000);
  await r.beat('stock', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(7000);
    await press('Next');
    await expectStep(page, 'putAway', 'done');
  }, 6000);
  await r.cut({ last: true });
});
