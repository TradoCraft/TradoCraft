import { expect, type Locator, test } from '@playwright/test';
import { choose, expectStep, field, next, overviewTab, railTo, searchPick, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 43: first things first', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
  const scroll = async (by: number) => {
    await page.mouse.move(800, 500);
    await page.mouse.wheel(0, by);
    await page.waitForTimeout(500);
  };
  /** Text in one go: key by key takes longer than the line. */
  const write = async (box: Locator, text: string) => {
    await box.click();
    await page.waitForTimeout(700);
    await page.keyboard.insertText(text);
    await expect(box).toHaveValue(text, { timeout: 3_000 }).catch(() => typeInto(box, text));
  };
  await expectStep(page, 'urgent', 'open');
  await railTo(page, 'Helpdesk');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await button('Helpdesk settings').click();
    await page.waitForTimeout(1200);
    await button('Automation rules').click();
    await expectStep(page, 'urgent', 'rule');
  }, 1500);
  const form = page.getByRole('alertdialog');
  // A new action is "Set priority" too, until another one is chosen.
  const added = form.getByRole('button', { name: /Set priority$/ });
  await r.beat('rule', async () => {
    await button('New rule').click();
    await write(field(form, 'Name'), 'Standing still');
    await page.waitForTimeout(800);
    await scroll(700);
    await write(field(form, 'Subject contains'), 'stopped');
  }, 1500);
  await r.beat('actions', async () => {
    await next(page);
    await expectStep(page, 'urgent', 'actions');
    await scroll(5000);
    await button('Add action').click();
    await choose(page, /^Priority$/, /^urgent$/);
    await button('Add action').click();
    await expect(added).toHaveCount(2);
    await added.last().click();
    await page.getByRole('menuitem', { name: 'Add tag', exact: true }).click();
    await write(field(form, 'Tag').last(), 'breakdown');
  }, 1200);
  await r.beat('mail', async () => {
    await next(page);
    await expectStep(page, 'urgent', 'mail');
    await scroll(5000);
    await button('Add action').click();
    await expect(added).toHaveCount(2);
    await added.last().click();
    await page.getByRole('menuitem', { name: 'Send e-mail', exact: true }).click();
    await scroll(5000);
    await write(field(form, 'Subject'), 'We are on it: {ticket_number}');
    await write(field(form, 'Message'), 'We call you within the hour.');
    await page.waitForTimeout(1500);
    await form.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'urgent', 'dryRun');
  }, 2500);
  await r.beat('try', async () => {
    await button('Try on a ticket').click();
    await searchPick(page, 'Ticket', 'CONV', /CONV-BELT-1M/);
    // The list of suggestions stays open until the field is left.
    await page.waitForTimeout(700);
    await page.mouse.click(960, 700);
    await form.getByRole('button', { name: 'Run test', exact: true }).click();
    await expectStep(page, 'urgent', 'monday');
  }, 3500);
  await r.beat('monday', async () => {
    await form.getByRole('button', { name: 'Close', exact: true }).click();
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Let three mails arrive' }).click();
    await expectStep(page, 'urgent', 'list');
  }, 1500);
  await r.beat('list', async () => {
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await page.getByRole('button', { name: 'All', exact: true }).click();
    await expect(page.getByRole('button', { name: 'Conveyor stopped' }).first()).toBeVisible();
  }, 5000);
  await r.beat('ticket', async () => {
    await page.getByRole('button', { name: 'Conveyor stopped' }).first().click();
    await expectStep(page, 'urgent', 'read');
  }, 6000);
  await r.beat('done', async () => {
    await next(page);
    await expectStep(page, 'urgent', 'done');
  }, 4000);
  await r.cut({ last: true });
});
