import { expect, test } from '@playwright/test';
import { choose, expectStep, field, overviewTab, railTo, scan, searchPick, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 34: the shelf is almost empty', async () => {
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
  await expectStep(page, 'replenish', 'shelf');
  await railTo(page, 'Stock');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('shelf', async () => {
    await press('Warehouses');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'New location', exact: true }).first().click();
    await typeInto(field(page, 'Code'), 'P-01');
    await page.waitForTimeout(800);
    await press('OK');
    await expect(dialog).toBeHidden();
    await expectStep(page, 'replenish', 'picking');
  }, 1200);
  await r.beat('picking', async () => {
    await page.getByRole('button', { name: /^P-01\b/ }).click();
    await page.waitForTimeout(1000);
    await choose(page, /^Type/, 'Picking');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'replenish', 'level');
  }, 1200);
  await r.beat('level', async () => {
    await stock('Fill picking locations');
    await page.waitForTimeout(800);
    await press('Minimum and maximum');
    await page.waitForTimeout(800);
    await press('Add product');
    await searchPick(page, 'Product', 'MOT-3P-055', /MOT-3P-055/);
    await choose(page, /^Picking location/, 'P-01');
    await typeInto(field(page, 'Minimum'), '4');
    await typeInto(field(page, 'Maximum'), '10');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'replenish', 'list');
  }, 1200);
  await r.beat('list', async () => {
    await stock('Fill picking locations');
    await expectStep(page, 'replenish', 'goods');
    await seen(page, 'MAIN/M-01 → MAIN/P-01');
  }, 4000);
  await r.beat('goods', async () => {
    await scan(page, 'Scan the goods', 'MOT-3P-055');
    await expectStep(page, 'replenish', 'fill');
  }, 3500);
  await r.beat('fill', async () => {
    await scan(page, 'Scan location MAIN/P-01', 'MAIN-P-01');
    await expectStep(page, 'replenish', 'stock');
  }, 3000);
  await r.beat('stock', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(7000);
    await press('Next');
    await expectStep(page, 'replenish', 'done');
  }, 6000);
  await r.cut({ last: true });
});
