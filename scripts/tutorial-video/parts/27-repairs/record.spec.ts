import { test } from '@playwright/test';
import { choose, expectStep, field, overviewTab, railTo, searchPick, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 27: a conveyor comes back', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  const tab = (name: string) => page.getByRole('tab', { name, exact: true }).click();
  await expectStep(page, 'repairs', 'announce');
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('announce', async () => {
    await page.waitForTimeout(4500);
    await button('Announce the repair').click();
    await expectStep(page, 'repairs', 'register');
  }, 1500);
  await r.beat('register', async () => {
    await railTo(page, 'Receiving');
    await overviewTab(page);
    await searchPick(page, 'Customer (optional)', 'Brightwheel', /Brightwheel/);
    await page.getByRole('checkbox', { name: 'PostNL', exact: true }).click();
    await page.waitForTimeout(1200);
    await button('Register parcel').click();
    await expectStep(page, 'repairs', 'open');
  }, 1500);
  await r.beat('open', async () => {
    await railTo(page, 'Repair intake');
    await page.waitForTimeout(1000);
    await button('Open parcel').click();
    await page.waitForTimeout(1500);
    await button('Open parcel').last().click();
    await expectStep(page, 'repairs', 'match');
  }, 1000);
  await r.beat('match', async () => {
    await tab('To process');
    await page.waitForTimeout(800);
    await button('Match with a repair').click();
    await seen(page, 'Score');
    await page.waitForTimeout(2500);
    await button('Match with a repair').last().click();
    await page.waitForTimeout(1200);
    await button('Confirm and link').click();
    await expectStep(page, 'repairs', 'route');
  }, 1000);
  await r.beat('route', async () => {
    await tab('To route');
    await page.waitForTimeout(800);
    await button('Route to department').click();
    await choose(page, /^Department/, 'Mechanical workshop');
    await page.waitForTimeout(1200);
    await button('Route to department').last().click();
    await expectStep(page, 'repairs', 'start');
  }, 1000);
  await r.beat('work', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(2000);
    await button('Start work').click();
    await expectStep(page, 'repairs', 'findings');
  }, 1000);
  await r.beat('findings', async () => {
    await typeInto(field(page, 'What was found'), 'The belt is worn.');
    await typeInto(field(page, 'Diagnosis'), 'New belt fitted, runs well.');
    await page.waitForTimeout(1500);
    await button('Save findings').click();
    await expectStep(page, 'repairs', 'ready');
  }, 1000);
  await r.beat('ready', async () => {
    await button('Mark as completed').click();
    await page.waitForTimeout(1000);
    await button('OK').click();
    await expectStep(page, 'repairs', 'ship');
  }, 1000);
  await r.beat('ship', async () => {
    await page.waitForTimeout(1200);
    await button('Mark as shipped back').click();
    await expectStep(page, 'repairs', 'done');
  }, 8000);
  await r.cut({ last: true });
});
