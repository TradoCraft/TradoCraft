import { expect, type Locator, test } from '@playwright/test';
import { chanceCard, choose, dragChance, expectStep, field, next, overviewTab, railTo, searchPick, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const hall = 'Conveyors for the second hall';

test('chapter 41: will they buy?', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const showBoard = () => page.getByRole('radio', { name: 'Board', exact: true }).or(page.getByRole('button', { name: 'Board', exact: true })).first().click();
  const board = async () => {
    await railTo(page, 'Opportunities');
    await overviewTab(page);
    await expect(chanceCard(page, hall)).toBeVisible();
  };
  /** Text in one go: key by key takes longer than the line, over a long page. */
  const write = async (box: Locator, text: string) => {
    await box.click();
    await page.waitForTimeout(700);
    await page.keyboard.insertText(text);
    await expect(box).toHaveValue(text, { timeout: 3_000 }).catch(() => typeInto(box, text));
  };
  await expectStep(page, 'chances', 'open');
  await railTo(page, 'Opportunities');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await showBoard();
    await expectStep(page, 'chances', 'add');
  }, 3500);
  await r.beat('add', async () => {
    await press('Add to lead');
    const form = page.getByRole('alertdialog');
    await write(field(form, 'Title'), hall);
    await searchPick(page, 'Customer', 'Brightwheel', /Brightwheel/);
    await write(field(form, 'Expected value (€)'), '29000');
    await page.waitForTimeout(1200);
    await form.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'chances', 'call');
  }, 1500);
  await r.beat('weight', async () => {}, 5000);
  await r.beat('call', async () => {
    await chanceCard(page, hall).click();
    await page.waitForTimeout(1000);
    // The activities are below everything else.
    await press('Show control');
    await page.waitForTimeout(700);
    await press('Schedule activity');
    const form = page.getByRole('alertdialog');
    // Over this long page a choice can take longer than `choose` waits: then it is already Call.
    await choose(page, /^To do|^Call/, 'Call');
    await write(field(form, 'Summary'), 'How many conveyors do they need?');
    await page.waitForTimeout(600);
    await form.getByRole('button', { name: 'Schedule activity', exact: true }).click();
    await expectStep(page, 'chances', 'called');
  }, 1200);
  await r.beat('called', async () => {
    await press('Mark done');
    const form = page.getByRole('alertdialog');
    await write(form.getByRole('textbox'), 'Twenty, in two months');
    await form.getByRole('button', { name: 'Mark done', exact: true }).click();
    await expectStep(page, 'chances', 'qualify');
  }, 2500);
  await r.beat('qualify', async () => {
    await board();
    await page.waitForTimeout(800);
    await dragChance(page, hall, 1);
    await expectStep(page, 'chances', 'quote');
  }, 2500);
  await r.beat('quote', async () => {
    await chanceCard(page, hall).click();
    await page.waitForTimeout(1500);
    // The page opens where it was left: at the activities.
    await page.mouse.move(800, 600);
    await page.mouse.wheel(0, -5000);
    await page.waitForTimeout(800);
    await expect(page.getByText('25 %', { exact: true }).or(page.getByRole('group', { name: /25 %/ })).first()).toBeVisible();
    await press('New quotation');
    await searchPick(page, 'Add product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await typeInto(field(page, 'Quantity'), '20');
    await expect(page.getByText('29.000,00').first()).toBeVisible();
    await press('Save draft');
    await expectStep(page, 'chances', 'proposal');
  }, 2000);
  await r.beat('proposal', async () => {
    await board();
    await expect(page.getByRole('group', { name: /^proposal, 1/ })).toBeVisible();
  }, 5000);
  await r.beat('lost', async () => {
    await next(page);
    await expectStep(page, 'chances', 'lost');
    await chanceCard(page, 'Pump retrofit').getByRole('button', { name: 'Move to…' }).click();
    await page.getByRole('menuitem', { name: 'Move to lost' }).click();
    const form = page.getByRole('alertdialog');
    await write(form.getByRole('textbox'), 'Chose a cheaper supplier');
    await page.waitForTimeout(800);
    await form.getByRole('button', { name: 'OK', exact: true }).click();
    await expectStep(page, 'chances', 'accept');
  }, 2000);
  await r.beat('accept', async () => {
    await page.getByRole('button', { name: 'Take me there' }).click();
    await press('Mark as sent');
    await page.waitForTimeout(1200);
    await press('Accepted');
    await expectStep(page, 'chances', 'done');
  }, 2000);
  await r.beat('won', async () => {
    // The page that Take me there left opens as a list again.
    await railTo(page, 'Opportunities');
    await overviewTab(page);
    await page.waitForTimeout(800);
    await showBoard();
    await expect(page.getByRole('group', { name: /^won, 1/ })).toBeVisible();
  }, 6000);
  await r.cut({ last: true });
});
