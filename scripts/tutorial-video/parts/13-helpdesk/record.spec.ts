import { expect, test } from '@playwright/test';
import { choose, expectStep, field, next, overviewTab, railTo, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 13: working a helpdesk ticket', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'helpdesk', 'note');
  // Off camera: the list, so that the film starts where the ticket is.
  await railTo(page, 'Helpdesk');
  await overviewTab(page);
  await page.getByRole('button', { name: 'All', exact: true }).click();
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('note', async () => {
    await page.getByRole('button', { name: /CONV-BELT-1M/ }).first().click();
    await page.waitForTimeout(1200);
    await page.getByRole('button', { name: 'Internal note' }).click();
    await typeInto(field(page, 'Internal note'), 'Maya wants a quotation for 8 conveyors.');
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'Add note', exact: true }).click();
    await expectStep(page, 'helpdesk', 'tag');
  }, 1200);
  await r.beat('tag', async () => {
    await typeInto(field(page, 'Add tag'), 'quotation');
    await page.getByRole('button', { name: 'Add', exact: true }).click();
    await expectStep(page, 'helpdesk', 'time');
  }, 1500);
  await r.beat('time', async () => {
    await page.getByRole('button', { name: 'Log time' }).click();
    await typeInto(field(page, 'Minutes'), '15');
    await typeInto(field(page, 'Note'), 'Read the request and replied');
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'helpdesk', 'escalate');
  }, 1200);
  await r.beat('escalate', async () => {
    await page.waitForTimeout(2500);
    await page.getByRole('button', { name: 'Pause', exact: true }).click();
    await page.keyboard.press('Alt+Shift+E');
    await expect(page.getByRole('alertdialog')).toBeVisible();
  }, 1200);
  await r.beat('reason', async () => {
    await choose(page, /^Escalate to/, /Support Agent/);
    await typeInto(field(page, 'Reason (required)'), 'Please check the delivery time.');
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'Escalate', exact: true }).last().click();
    await expect(page.getByRole('alertdialog')).toBeHidden();
  }, 1000);
  // Off camera: the tutorial was paused so that the shortcut reached the ticket.
  await page.getByRole('button', { name: 'Resume', exact: true }).click();
  await expectStep(page, 'helpdesk', 'tour');
  await r.beat('answers', async () => {
    await takeMeThere(page);
  }, 4000);
  await next(page);
  await expectStep(page, 'helpdesk', 'done');
  await r.cut();
});
