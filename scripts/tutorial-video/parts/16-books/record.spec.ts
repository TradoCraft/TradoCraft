import { type Page, test } from '@playwright/test';
import { expectStep, railTo } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const segment = (page: Page, name: string) =>
  page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();

test('chapter 16: starting the books', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'books', 'open');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('setup', async () => {
    await railTo(page, 'Accounting');
    await expectStep(page, 'books', 'setup');
    await page.waitForTimeout(800);
    await segment(page, 'Posting');
    await page.waitForTimeout(2000);
    await page.getByRole('button', { name: 'Set up accounting' }).click();
    await expectStep(page, 'books', 'automatic');
  }, 3000);
  await r.beat('automatic', async () => {
    await page.getByRole('switch', { name: /^Automatic posting/ }).click();
    await expectStep(page, 'books', 'earlier');
  }, 1500);
  await r.beat('earlier', async () => {
    await page.getByRole('button', { name: 'Post them', exact: true }).click();
    const dialog = page.getByRole('alertdialog');
    await dialog.waitFor();
    await page.waitForTimeout(3000);
    await dialog.getByRole('button', { name: 'Post them', exact: true }).click();
    await expectStep(page, 'books', 'entry');
  }, 1200);
  await r.beat('entries', async () => {
    await segment(page, 'Entries');
  }, 3500);
  await r.beat('read', async () => {
    await page.getByRole('button', { name: /SAL/ }).first().click();
    await expectStep(page, 'books', 'read');
  }, 5000);
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await expectStep(page, 'books', 'done');
  await r.cut();
});
