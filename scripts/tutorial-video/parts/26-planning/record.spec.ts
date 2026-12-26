import { expect, test } from '@playwright/test';
import { choose, expectStep, overviewTab, railTo, seen, takeMeThere } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 26: what do we need?', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  await expectStep(page, 'planning', 'order');
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('order', async () => {
    await page.waitForTimeout(3500);
    await button('Take the big order').click();
    await expectStep(page, 'planning', 'run');
  }, 1000);
  await r.beat('open', async () => {
    await railTo(page, 'Production');
    await overviewTab(page);
    await page.waitForTimeout(1500);
    await button('Planning proposals').click();
    await seen(page, 'Run planning');
  }, 1000);
  await r.beat('run', async () => {
    await page.waitForTimeout(800);
    await button('Run planning').click();
    await expectStep(page, 'planning', 'read');
  }, 3000);
  await r.beat('read', async () => {
    await expect(button('Create order')).toHaveCount(2);
  }, 9000);
  await button('Next').last().click();
  await expectStep(page, 'planning', 'build');
  await r.beat('build', async () => {
    await page.waitForTimeout(1200);
    await button('Create order').first().click();
    await expectStep(page, 'planning', 'buy');
    await expect(button('Create order')).toHaveCount(1);
  }, 2000);
  await r.beat('buy', async () => {
    await button('Create order').click();
    await choose(page, /no preferred supplier/, 'Voltaic Drives Ltd');
    await page.waitForTimeout(1200);
    await button('Create order').last().click();
    await expectStep(page, 'planning', 'approve');
  }, 1000);
  await r.beat('approve', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(2500);
    await button('Approve').last().click();
    await expectStep(page, 'planning', 'sooner');
  }, 1500);
  await r.beat('sooner', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1500);
    await button('Reschedule').click();
    await expectStep(page, 'planning', 'again');
  }, 1500);
  await r.beat('again', async () => {
    await button('Run planning').click();
    await expectStep(page, 'planning', 'done');
    await seen(page, 'Nothing to buy or build.');
  }, 8000);
  await r.cut({ last: true });
});
