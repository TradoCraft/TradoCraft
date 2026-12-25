import { expect, test } from '@playwright/test';
import { choose, expectStep, field, railTo, searchPick, takeMeThere, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

const barcode = '2000000000015';

test('chapter 20: barcodes and counting', async () => {
  const r = await Recorder.open();
  const { page } = r;
  const press = (name: string | RegExp) => page.getByRole('button', { name, exact: true }).last().click();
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
  await expectStep(page, 'scanning', 'barcode');
  await takeMeThere(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('barcode', async () => {
    await press('Edit');
    await page.waitForTimeout(800);
    await typeInto(field(page, 'Add a barcode'), barcode);
    await page.waitForTimeout(600);
    await page.keyboard.press('Enter');
    await page.waitForTimeout(1500);
    await press('Save');
    await expectStep(page, 'scanning', 'count');
  }, 1200);
  await r.beat('count', async () => {
    await railTo(page, 'Stock');
    await page.waitForTimeout(800);
    await press('Stock counts');
    await page.waitForTimeout(800);
    await press('New count');
    await choose(page, /^Warehouse/, /^MAIN/);
    await searchPick(page, 'Only one product (optional)', 'CONV-BELT-1M', /^CONV-BELT-1M/);
    await page.waitForTimeout(1000);
    await press('Start count');
    await expectStep(page, 'scanning', 'scan');
  }, 1000);
  await r.beat('scan', async () => {
    for (let i = 0; i < 4; i++) {
      await scan('Scan', barcode);
      await page.waitForTimeout(900);
    }
    await page.waitForTimeout(1500);
    await press('Post count');
    await page.waitForTimeout(1200);
    await page.getByRole('alertdialog').getByRole('button', { name: 'Post count', exact: true }).click();
    await expectStep(page, 'scanning', 'done');
  }, 2500);
  await r.cut();
});
