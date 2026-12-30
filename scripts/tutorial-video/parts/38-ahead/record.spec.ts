import { test } from '@playwright/test';
import { expectStep, fillClosure, fillForecast, overviewTab, railTo, seen, takeMeThere } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 38: look ahead', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const dialog = page.getByRole('alertdialog');
  const save = async () => {
    await page.waitForTimeout(1200);
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
  };
  const plan = async (then: string) => {
    await takeMeThere(page);
    await page.waitForTimeout(1200);
    await press('Run planning');
    await expectStep(page, 'ahead', then);
  };
  await expectStep(page, 'ahead', 'forecast');
  await railTo(page, 'Production');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('forecast', async () => {
    await press('Planning proposals');
    await page.waitForTimeout(1200);
    await press('Demand forecasts');
    await page.waitForTimeout(800);
    await press('New forecast');
    await fillForecast(page, 'CONV-BELT-1M', 2, '20');
    await save();
    await expectStep(page, 'ahead', 'run');
  }, 1500);
  await r.beat('run', async () => {
    await plan('read');
    await seen(page, 'MOT-3P-055 · 3-Phase AC Motor');
  }, 6000);
  await r.beat('supplier', async () => {
    await press('Next');
    await expectStep(page, 'ahead', 'supplier');
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await press('Suppliers');
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: /Voltaic Drives Ltd/ }).first().click();
    await expectStep(page, 'ahead', 'preferred');
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: 'Edit', exact: true }).nth(1).click();
    await page.waitForTimeout(800);
    await dialog.getByRole('switch', { name: 'Preferred supplier' }).click();
    await save();
    await expectStep(page, 'ahead', 'again');
  }, 1000);
  await r.beat('again', () => plan('closed'), 5000);
  await r.beat('closed', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1000);
    await press('Add closure');
    await fillClosure(page, 10, 16);
    await save();
    await expectStep(page, 'ahead', 'earlier');
  }, 1500);
  await r.beat('earlier', () => plan('order'), 5000);
  await r.beat('order', async () => {
    await press('Take the order');
    await expectStep(page, 'ahead', 'sold', 60_000);
    await takeMeThere(page);
    await seen(page, 'Ordered: 5 · Still expected: 15');
  }, 5000);
  await r.beat('automatic', async () => {
    await press('Next');
    await expectStep(page, 'ahead', 'automatic');
    await takeMeThere(page);
    await page.waitForTimeout(1000);
    await press('Automatic planning');
    await page.waitForTimeout(1200);
    await dialog.getByRole('switch', { name: 'Plan automatically' }).click();
    await save();
    await expectStep(page, 'ahead', 'done');
  }, 6000);
  await r.cut({ last: true });
});
