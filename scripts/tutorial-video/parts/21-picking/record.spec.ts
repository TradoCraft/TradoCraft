import { expect, test } from '@playwright/test';
import { expectStep, field, railTo, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 21: picking, packing and shipping', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const button = (name: string | RegExp) => page.getByRole('button', { name, exact: true });
  const press = (name: string | RegExp) => button(name).last().click();
  /** A scan at the pace of a person: the code appears at once, then Enter. */
  const scan = async (label: string, code: string) => {
    const box = page.getByRole('textbox', { name: new RegExp(`^${label}`) });
    await box.waitFor();
    if (!(await box.evaluate((e) => e === document.activeElement))) await box.click();
    await page.waitForTimeout(400);
    await page.keyboard.type(code, { delay: 15 });
    await expect(box).toHaveValue(code);
    await page.waitForTimeout(300);
    await page.keyboard.press('Enter');
  };
  await expectStep(page, 'picking', 'orders');
  await page.waitForTimeout(1000);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('orders', async () => {
    await press('Prepare two orders');
    await expectStep(page, 'picking', 'plan');
  }, 1500);
  await r.beat('plan', async () => {
    await railTo(page, 'Deliveries');
    await page.waitForTimeout(800);
    await press('Pick lists');
    await page.waitForTimeout(800);
    await press('Plan picking');
    await page.waitForTimeout(1000);
    const notes = page.getByRole('checkbox', { name: /^Select DN/ });
    await expect(notes).toHaveCount(2);
    for (const i of [0, 1]) {
      await notes.nth(i).click();
      await page.waitForTimeout(500);
    }
    await press('Make pick lists (2)');
    await page.waitForTimeout(1200);
    await press('Make pick lists');
    await expectStep(page, 'picking', 'open');
  }, 1200);
  await r.beat('place', async () => {
    await page.getByRole('button', { name: /^PL/ }).first().click();
    await expectStep(page, 'picking', 'place');
    await page.waitForTimeout(1500);
    await scan('Scan location TUT/A-01', 'TUT-A-01');
    await expectStep(page, 'picking', 'goods');
  }, 1500);
  await r.beat('goods', async () => {
    await scan('Scan TUT-ROLLER', 'TUT-ROLLER');
    await page.waitForTimeout(1500);
    await scan('Scan TUT-ROLLER', 'TUT-ROLLER');
    await expectStep(page, 'picking', 'button');
    await page.waitForTimeout(2000);
    await press('4 pcs picked');
    await expectStep(page, 'picking', 'short');
  }, 1200);
  await r.beat('short', async () => {
    await press('Less found');
    await page.waitForTimeout(1000);
    await typeInto(field(page, 'How much did you pick?'), '2');
    await page.waitForTimeout(1800);
    await press('Confirm');
    await expectStep(page, 'picking', 'pack');
  }, 1500);
  await r.beat('pack', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1200);
    await scan('Scan into package 1', 'TUT-ROLLER');
    await page.waitForTimeout(1200);
    await scan('Scan into package 1', 'TUT-ROLLER');
    await expectStep(page, 'picking', 'weight');
    await press('Edit');
    await page.waitForTimeout(800);
    await typeInto(field(page, 'Weight (kg)'), '3.5');
    await page.waitForTimeout(800);
    await press('Save');
    await expectStep(page, 'picking', 'papers');
  }, 1200);
  await r.beat('ship', async () => {
    await press('Next');
    await expectStep(page, 'picking', 'ship');
    await press('Ship');
    await page.waitForTimeout(800);
    await typeInto(field(page, 'Tracking number'), 'DEMO-0001');
    await page.waitForTimeout(1000);
    await press('Ship');
    await expectStep(page, 'picking', 'second');
  }, 1500);
  await r.beat('second', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1200);
    for (const done of ['4 of 4 pcs packed', '2 of 2 pcs packed']) {
      await button('Rest in package 1').first().click();
      await seen(page, done);
      await page.waitForTimeout(700);
    }
    await press('Ship');
    await page.waitForTimeout(1000);
    await press('Ship');
    await expectStep(page, 'picking', 'rest');
  }, 1200);
  await r.beat('rest', async () => {
    await takeMeThere(page);
    await expect(button('New delivery')).toBeVisible();
    await page.waitForTimeout(1500);
    await press('Next');
    await expectStep(page, 'picking', 'done');
  }, 3500);
  await r.cut();
});
