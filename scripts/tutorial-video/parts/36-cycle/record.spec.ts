import { test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 36: count a little every day', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  await expectStep(page, 'cycle', 'plan');
  await railTo(page, 'Stock');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('plan', async () => {
    await press('Stock counts');
    await page.waitForTimeout(1500);
    await press('Planned counts');
    await page.waitForTimeout(1500);
    await press('Settings');
    await page.waitForTimeout(3000);
    await press('Save');
    await expectStep(page, 'cycle', 'classes');
  }, 1500);
  await r.beat('classes', async () => {
    await page.waitForTimeout(9000);
    await press('Next');
    await expectStep(page, 'cycle', 'now');
  }, 1500);
  await r.beat('now', async () => {
    await press('Make a count now');
    await expectStep(page, 'cycle', 'first');
  }, 3000);
  await r.beat('first', async () => {
    await typeInto(field(page, /^MOT-3P-055 /), '2');
    await typeInto(field(page, /^PLC-BASE /), '30');
    await typeInto(field(page, /^VFD-3P-055 /), '15');
    await page.waitForTimeout(1000);
    await press('Check');
    await expectStep(page, 'cycle', 'second');
  }, 2500);
  await r.beat('second', async () => {
    await typeInto(field(page, /^MOT-3P-055 /), '3');
    await page.waitForTimeout(1000);
    await press('Post count');
    await page.waitForTimeout(2000);
    await page.getByRole('alertdialog').getByRole('button', { name: 'Post count', exact: true }).click();
    await expectStep(page, 'cycle', 'accuracy');
  }, 1500);
  await r.beat('accuracy', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(9000);
    await press('Next');
    await expectStep(page, 'cycle', 'done');
  }, 6000);
  await r.cut({ last: true });
});
