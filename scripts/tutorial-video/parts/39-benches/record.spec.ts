import { test } from '@playwright/test';
import { expectStep, field, fillWorkCentre, fillWorkStep, overviewTab, railTo, searchPick, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 39: benches and work steps', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const dialog = page.getByRole('alertdialog');
  await expectStep(page, 'benches', 'first');
  await railTo(page, 'Production');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('bench', async () => {
    await press('Work centres');
    await page.waitForTimeout(1000);
    await press('Add work centre');
    await fillWorkCentre(page, 'BENCH-1', 'Assembly bench 1', '45');
    await expectStep(page, 'benches', 'second');
  }, 1000);
  await r.beat('second', async () => {
    await press('Add work centre');
    await fillWorkCentre(page, 'BENCH-2', 'Assembly bench 2', '45');
    await expectStep(page, 'benches', 'revision');
  }, 2500);
  await r.beat('revision', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1000);
    await page.getByRole('tab', { name: 'Bill of materials' }).click();
    await page.waitForTimeout(1000);
    await press('New revision');
    await expectStep(page, 'benches', 'steps');
  }, 1500);
  await r.beat('steps', async () => {
    await fillWorkStep(page, 0, 'Assemble', '60', '60');
    await fillWorkStep(page, 1, 'Test run', '0', '15');
    await page.waitForTimeout(1200);
    await press('Save draft');
    await expectStep(page, 'benches', 'activate');
    await page.waitForTimeout(1000);
    await press('Activate');
    await expectStep(page, 'benches', 'cost');
  }, 1500);
  await r.beat('cost', async () => {
    await press('Cost roll-up');
    await seen(page, '101,25');
    await page.waitForTimeout(3000);
    await typeInto(field(dialog, 'Quantity'), '10');
    await dialog.getByRole('button', { name: 'Calculate' }).click();
    await seen(page, '60,75');
  }, 5000);
  await r.beat('build', async () => {
    await dialog.getByRole('button', { name: 'Close' }).click();
    await press('Next');
    await expectStep(page, 'benches', 'build');
    await takeMeThere(page);
    await page.waitForTimeout(800);
    await press('Build for stock');
    await searchPick(page, 'Product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await page.waitForTimeout(1000);
    await press('Release to production');
    await expectStep(page, 'benches', 'start');
  }, 3000);
  await r.beat('work', async () => {
    await page.getByRole('button', { name: 'Start operation', exact: true }).first().click();
    await expectStep(page, 'benches', 'finish');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Finish operation', exact: true }).first().click();
    await typeInto(field(dialog, 'Minutes worked'), '150');
    await page.waitForTimeout(1200);
    await dialog.getByRole('button', { name: 'Finish operation', exact: true }).click();
    await expectStep(page, 'benches', 'compare');
  }, 1500);
  await r.beat('compare', async () => {
    await seen(page, '112,50');
    await page.getByText('Actual').first().scrollIntoViewIfNeeded().catch(() => {});
  }, 7000);
  await press('Next');
  await expectStep(page, 'benches', 'done');
  await r.cut({ last: true });
});
