import { expect, type Locator, test } from '@playwright/test';
import { choose, expectStep, field, railTo, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const question = 'Who buys the most?';

test('chapter 42: who buys the most?', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
  const pick = (name: string) => page.getByRole('menuitem', { name, exact: true }).click();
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
  const run = async () => {
    await scroll(5000);
    await button('Run').click();
  };
  await expectStep(page, 'report', 'open');
  await railTo(page, 'Reports');
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await button('New report').click();
    await expectStep(page, 'report', 'count');
  }, 1500);
  await r.beat('count', async () => {
    // A drop-down is called after what is chosen in it.
    await choose(page, /^Customers$/, 'Orders');
    await button('Add grouping').click();
    await choose(page, /^Number$/, 'Customer');
    await button('Add column').click();
    await page.waitForTimeout(700);
    await run();
    await expectStep(page, 'report', 'total');
  }, 700);
  await r.beat('result', async () => {
    await scroll(5000);
  }, 3500);
  await r.beat('total', async () => {
    await scroll(-5000);
    await button('Add column').click();
    await choose(page, /^Number$/, /^Total$/);
    // The last of the two: the first one belongs to the number of records.
    await expect(page.getByRole('button', { name: 'Count', exact: true })).toHaveCount(2);
    await button('Count').click();
    await pick('Sum');
    await scroll(400);
    await button('Add sort').click();
    // The grouping above is on the customer too: wait for the new row.
    await expect(page.getByRole('checkbox', { name: 'Descending' })).toBeVisible();
    await button('Customer').click();
    await pick('Total (sum)');
    await page.getByRole('checkbox', { name: 'Descending' }).click();
    await page.waitForTimeout(600);
    await run();
    await expectStep(page, 'report', 'chart');
  }, 500);
  await r.beat('top', async () => {
    await scroll(5000);
  }, 3500);
  await r.beat('chart', async () => {
    await choose(page, /^No chart$/, 'Pie');
    await scroll(5000);
    await button('Number of records (count)').click();
    await pick('Total (sum)');
    await run();
    await expectStep(page, 'report', 'save');
  }, 500);
  await r.beat('risk', async () => {
    await scroll(5000);
  }, 5000);
  await r.beat('save', async () => {
    await scroll(-9000);
    await write(field(page, 'Name'), question);
    await page.getByRole('switch', { name: 'Share with everyone in the company' }).click();
    await page.waitForTimeout(800);
    await scroll(9000);
    await scroll(-300);
    await button('Save').click();
    await expectStep(page, 'report', 'pdf');
  }, 4000);
  await r.beat('pdf', async () => {
    await button('Export PDF').click();
    await expectStep(page, 'report', 'mail');
    // Until the browser's own note about the download is gone.
  }, 6500);
  await r.beat('mail', async () => {
    await takeMeThere(page);
    await button('New schedule').click();
    const form = page.getByRole('alertdialog');
    await write(field(form, 'Name'), 'Best customers');
    await choose(page, /^Report$/, question);
    await form.getByRole('checkbox', { name: 'Admin User' }).click();
    await page.waitForTimeout(1500);
    await form.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'report', 'done');
  }, 1000);
  await r.beat('done', async () => {}, 4000);
  await r.cut({ last: true });
});
