import { test } from '@playwright/test';
import { drawSignature, expectStep, field, overviewTab, railTo, searchPick, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 28: Tom goes to Brightwheel', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  const tick = (name: string) => page.getByRole('checkbox', { name }).click();
  await expectStep(page, 'service', 'plan');
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('plan', async () => {
    await railTo(page, 'Jobs');
    await overviewTab(page);
    await button('New job').click();
    await typeInto(field(page, 'Title'), 'Put the conveyor back');
    await searchPick(page, 'Customer', 'Brightwheel', /Brightwheel/);
    await tick('Tom Technician');
    await typeInto(field(page, 'Tasks'), 'Put the conveyor in place\nTest it');
    await page.waitForTimeout(1500);
    await button('Save').click();
    await expectStep(page, 'service', 'start');
  }, 1500);
  await r.beat('begin', async () => {
    await page.waitForTimeout(2500);
    await button('Start job').click();
    await expectStep(page, 'service', 'tasks');
  }, 1000);
  await r.beat('tasks', async () => {
    await page.waitForTimeout(1000);
    await tick('Put the conveyor in place');
    await page.waitForTimeout(1200);
    await tick('Test it');
    await expectStep(page, 'service', 'time');
  }, 1000);
  await r.beat('time', async () => {
    await button('Log work').click();
    await page.waitForTimeout(2500);
    await button('Save').click();
    await expectStep(page, 'service', 'part');
  }, 1000);
  await r.beat('part', async () => {
    await button('Add part').click();
    await typeInto(field(page, 'Description'), 'Floor bolts');
    await typeInto(field(page, 'Quantity'), '4');
    await page.waitForTimeout(1500);
    await button('Save').click();
    await expectStep(page, 'service', 'sign');
  }, 1500);
  await r.beat('sign', async () => {
    await button('Capture signature').click();
    await typeInto(field(page, 'Name of the signer'), 'Maya Okafor');
    await page.waitForTimeout(800);
    await drawSignature(page);
    await page.waitForTimeout(1500);
    await button('Save').click();
    await expectStep(page, 'service', 'complete');
  }, 2000);
  await r.beat('complete', async () => {
    await button('Complete job').click();
    await typeInto(field(page, 'What was done (and anything left open)'), 'Conveyor in place, runs well.');
    await page.waitForTimeout(1000);
    await button('Complete job').last().click();
    await expectStep(page, 'service', 'report');
  }, 1000);
  await r.beat('report', async () => {
    // The app makes the report; only the browser's own download bubble stays out of the picture.
    await page.evaluate(() => {
      const click = HTMLAnchorElement.prototype.click;
      HTMLAnchorElement.prototype.click = function (this: HTMLAnchorElement) {
        if (!this.download) click.call(this);
      };
    });
    await page.waitForTimeout(1200);
    await button('View report (PDF)').click();
    await page.waitForTimeout(3000);
    await button('Next').click();
    await expectStep(page, 'service', 'done');
  }, 8000);
  await r.cut({ last: true });
});
