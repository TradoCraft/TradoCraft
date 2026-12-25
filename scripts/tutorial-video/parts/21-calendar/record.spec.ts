import { type Page, test } from '@playwright/test';
import { expectStep, field, railTo, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

/** Takes the nth time that Find a time offers in the meeting form. */
async function findTime(page: Page, nth: number) {
  // The times appear at the end of the form.
  await page.mouse.move(960, 500);
  await page.mouse.wheel(0, 900);
  await page.waitForTimeout(700);
  await page.getByRole('button', { name: 'Find a time', exact: true }).click();
  const time = page.getByRole('checkbox', { name: /\d\d:\d\d–\d\d:\d\d$/ }).nth(nth);
  await time.waitFor();
  await page.mouse.wheel(0, 900);
  await page.waitForTimeout(1800);
  await time.click();
  await page.waitForTimeout(1200);
}

test('chapter 21: the calendar', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const tick = (name: string) => page.getByRole('checkbox', { name, exact: true }).click();
  await expectStep(page, 'calendar', 'open');
  await railTo(page, 'Calendar');
  await expectStep(page, 'calendar', 'room');
  await page.waitForTimeout(1000);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('room', async () => {
    await press('Calendar settings');
    await page.waitForTimeout(1200);
    await typeInto(field(page, 'Name'), 'Meeting room');
    await typeInto(field(page, 'Seats'), '8');
    await press('Add');
    await expectStep(page, 'calendar', 'plan');
    await page.waitForTimeout(1500);
    await press('Save');
  }, 1000);
  await r.beat('plan', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1800);
    await press('Plan meeting');
    await typeInto(field(page, 'Title'), 'Installation at Brightwheel');
    await page.waitForTimeout(600);
    await tick('Add colleague');
    await page.waitForTimeout(1000);
    await tick('Dina Dispatcher');
    await page.waitForTimeout(800);
    await press('Save');
    await page.waitForTimeout(800);
    await tick('Meeting room');
  }, 1200);
  await r.beat('time', async () => {
    await findTime(page, 0);
    await press('Save');
    await expectStep(page, 'calendar', 'look');
  }, 1000);
  await r.beat('look', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1500);
    const meeting = page.getByRole('button', { name: /Installation at Brightwheel/ }).first();
    // The first free time can be next week.
    if (!(await meeting.isVisible())) await page.getByRole('button', { name: 'Next', exact: true }).first().click();
    await page.waitForTimeout(1500);
    await meeting.click();
  }, 3500);
  await press('Next');
  await expectStep(page, 'calendar', 'move');
  await r.beat('move', async () => {
    await page.waitForTimeout(1000);
    await press('Change');
    await page.waitForTimeout(1000);
    await findTime(page, 1);
    await press('Save');
    await expectStep(page, 'calendar', 'people');
  }, 1500);
  await r.beat('people', async () => {
    await press('Only me');
    await page.waitForTimeout(1200);
    await tick('Dina Dispatcher');
    await page.waitForTimeout(1000);
    await press('Show');
    await page.waitForTimeout(1500);
    // The last step has no highlight, so the calendar can be seen.
    await press('Next');
    await expectStep(page, 'calendar', 'done');
  }, 4000);
  await r.cut();
});
