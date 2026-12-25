import { type Page, test } from '@playwright/test';
import { expectStep, field, overviewTab, pickLaterMonth, railTo, searchPick, seen, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

/** Adds prices from 1 and from 25 pieces, starting today or in a later month, in the open window. */
async function newPrices(page: Page, months: number, prices: string[]) {
  await page.getByRole('button', { name: 'New prices from a date', exact: true }).click();
  await page.waitForTimeout(800);
  await page.getByRole('button', { name: /^Prices start on/ }).click();
  await page.waitForTimeout(800);
  if (months > 0) await pickLaterMonth(page, months, 0);
  await page.waitForTimeout(500);
  await page.getByRole('button', { name: 'OK', exact: true }).click();
  await page.getByRole('button', { name: 'Add a quantity break', exact: true }).click();
  for (const [i, quantity] of ['1', '25'].entries()) {
    await typeInto(field(page, 'From quantity').nth(i), quantity);
    await typeInto(field(page, 'Unit price').nth(i), prices[i]);
  }
  await page.waitForTimeout(1500);
  await page.getByRole('button', { name: 'Save', exact: true }).last().click();
}

test('chapter 23: buying at the right price', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  await expectStep(page, 'offers', 'product');
  await takeMeThere(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('product', async () => {
    await press('Add product');
    await searchPick(page, 'Product', 'VFD-3P-055', /^VFD-3P-055/);
    await typeInto(field(page, 'Lead time (days)'), '5');
    await typeInto(field(page, 'Min. order qty'), '1');
    await page.waitForTimeout(1200);
    await press('Save');
    await expectStep(page, 'offers', 'breaks');
  }, 1200);
  await r.beat('breaks', async () => {
    await page.getByRole('group', { name: /^VFD-3P-055/ }).getByRole('button', { name: 'Prices by date', exact: true }).click();
    await page.waitForTimeout(1000);
    await newPrices(page, 0, ['46', '41']);
    await expectStep(page, 'offers', 'later');
  }, 1500);
  await r.beat('later', async () => {
    await newPrices(page, 1, ['48', '43']);
    await expectStep(page, 'offers', 'order');
  }, 3500);
  await press('Close');
  await r.beat('order', async () => {
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await page.waitForTimeout(600);
    await page.getByRole('radio', { name: 'Purchase orders', exact: true }).or(page.getByRole('button', { name: 'Purchase orders', exact: true })).first().click();
    await page.waitForTimeout(800);
    await press('New purchase order');
    await searchPick(page, 'Supplier', 'Ironbridge', /Ironbridge/);
    await page.waitForTimeout(1500);
    await typeInto(field(page, 'Quantity').last(), '25');
    await seen(page, '1.025');
    await page.waitForTimeout(2500);
  }, 500);
  await r.beat('read', async () => {
    await press('Save');
    await expectStep(page, 'offers', 'read');
    await page.waitForTimeout(4500);
    await press('Next');
    await expectStep(page, 'offers', 'done');
  }, 3000);
  await r.cut();
});
