import { test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 37: call back a bad lot', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const dialog = page.getByRole('alertdialog');
  const confirm = (name: string) => dialog.getByRole('button', { name, exact: true }).click();
  const handled = async (note?: string) => {
    await page.getByRole('button', { name: 'Edit', exact: true }).first().click();
    await page.waitForTimeout(1000);
    if (note) await typeInto(field(page, 'Note'), note);
    await dialog.getByRole('switch', { name: /^Dealt with/ }).click();
    await page.waitForTimeout(1200);
    await confirm('Save');
  };
  await expectStep(page, 'recall', 'goods');
  await railTo(page, 'Stock');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('goods', async () => {
    await press('Prepare the sensors');
    await expectStep(page, 'recall', 'open', 60_000);
    await press('Lots');
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: /LS-2024-07/ }).first().click();
    await expectStep(page, 'recall', 'block');
  }, 2500);
  await r.beat('block', async () => {
    await press('Block');
    await typeInto(field(page, 'Reason'), 'Fails when warm');
    await page.waitForTimeout(1000);
    await confirm('Block');
    await expectStep(page, 'recall', 'trace');
  }, 2000);
  await r.beat('trace', async () => {
    await press('Trace');
    await page.waitForTimeout(6000);
    await press('Next');
    await expectStep(page, 'recall', 'call');
  }, 1000);
  await r.beat('call', async () => {
    await press('Call back');
    await typeInto(field(page, 'Reason'), 'Fails when warm');
    await page.waitForTimeout(800);
    await confirm('Call back');
    await expectStep(page, 'recall', 'phone');
  }, 3500);
  await r.beat('phone', async () => {
    await handled('Called, sends them back');
    await expectStep(page, 'recall', 'write');
  }, 2000);
  await r.beat('write', async () => {
    await press('Write to the customers');
    await page.waitForTimeout(1500);
    await typeInto(field(page, 'Subject'), 'Please send back your sensors');
    await typeInto(field(page, 'Message'), 'You received: {{goods}}');
    await page.waitForTimeout(1200);
    await press('Save and preview');
    await expectStep(page, 'recall', 'send');
  }, 1500);
  await r.beat('send', async () => {
    await page.getByRole('button', { name: /^Brightwheel Logistics BV/ }).click();
    await page.waitForTimeout(4000);
    await press('Confirm mailing');
    await page.waitForTimeout(1500);
    await confirm('Queue mailing');
    await expectStep(page, 'recall', 'answer');
    // The worker sends the mail.
    await page.waitForTimeout(3500);
  }, 500);
  await r.beat('finish', async () => {
    await takeMeThere(page);
    await page.waitForTimeout(1500);
    await handled();
    await expectStep(page, 'recall', 'close');
    await page.waitForTimeout(1500);
    await press('Close the recall');
    await expectStep(page, 'recall', 'done');
  }, 6000);
  await r.cut({ last: true });
});
