import { expect, test } from '@playwright/test';
import { expectStep, field, overviewTab, railTo, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 9: price zones and prices', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'prices', 'openAdmin');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('admin', async () => {
    await railTo(page, 'Administration');
    await overviewTab(page);
    await expectStep(page, 'prices', 'zone');
  });
  await r.beat('zones', async () => {
    await page.getByRole('button', { name: 'Price zones' }).click();
    await expect(page.getByRole('button', { name: 'New price zone' })).toBeVisible();
  }, 2500);
  await r.beat('zone', async () => {
    await page.getByRole('button', { name: 'New price zone' }).click();
    await typeInto(field(page, 'Code'), 'TUT-EXPORT');
    await typeInto(field(page, 'Name'), 'Export zone');
    await page.waitForTimeout(600);
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'prices', 'openCart');
  }, 1200);
  await r.beat('cart', async () => {
    await takeMeThere(page);
    await expectStep(page, 'prices', 'priceExport');
    await page.getByRole('tab', { name: 'Prices' }).click();
  }, 2000);
  await r.beat('exportDialog', async () => {
    await page.getByRole('button', { name: /New price/ }).click();
    await expect(field(page, 'TUT-EXPORT')).toBeVisible();
    await typeInto(field(page, 'TUT-EXPORT'), '1450');
  }, 1500);
  await r.beat('exportSave', async () => {
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'prices', 'priceHome');
  }, 1500);
  await r.beat('homeDialog', async () => {
    await page.getByRole('button', { name: /New price/ }).click();
    await typeInto(field(page, 'Z1'), '1200');
  }, 1500);
  await r.beat('homeSave', async () => {
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'prices', 'done');
  }, 4000);
  await r.cut();
});
