import { expect, test } from '@playwright/test';
import { dragWorkUp, expectStep, findSlotOnThatDay, moveToBench, overviewTab, railTo } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 40: a full bench', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  let day = '';
  await expectStep(page, 'fullBench', 'orders');
  await railTo(page, 'Production');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('orders', async () => {
    await press('Release the two orders');
    await expectStep(page, 'fullBench', 'open');
  }, 2500);
  await r.beat('open', async () => {
    await press('Capacity');
    await page.waitForTimeout(1500);
    await press('Work-centre board');
    await page.waitForTimeout(1500);
    // The free Monday is mostly in the next week, but on a weekend the work of chapter 39 can fill that one.
    const full = page.getByText('Too much for one day', { exact: true });
    for (let week = 0; week < 8 && !(await full.isVisible()); week++) {
      await page.getByRole('button', { name: 'Next', exact: true }).first().click();
      await full.waitFor({ timeout: 3_000 }).catch(() => {});
    }
    await expectStep(page, 'fullBench', 'full');
  }, 2500);
  await r.beat('full', async () => {}, 7000);
  await r.beat('list', async () => {
    await press('Next');
    await expectStep(page, 'fullBench', 'move');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'Order of work' }).first().click();
    await expect(page.getByRole('button', { name: 'Find a free slot' })).toHaveCount(4);
  }, 3000);
  await r.beat('slot', async () => {
    day = await findSlotOnThatDay(page, 2);
    await expect(page.getByRole('group', { name: new RegExp(`^BENCH-2 · .*\\s${day}`) })).toBeVisible();
  }, 4000);
  await r.beat('move', async () => {
    await moveToBench(page, 'BENCH-2', day);
    await expectStep(page, 'fullBench', 'queue');
  }, 2500);
  await r.beat('queue', async () => {
    await expect(page.getByRole('button', { name: 'Find a free slot' })).toHaveCount(3);
    await dragWorkUp(page, 2, 1);
    await expectStep(page, 'fullBench', 'done');
  }, 3000);
  await r.beat('board', async () => {
    await press('Close');
  }, 6000);
  await r.cut({ last: true });
});
