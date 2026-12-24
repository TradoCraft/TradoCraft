import { expect, type Page, test } from '@playwright/test';
import { choose, expectStep, field, next, railTo, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

/** Adds one product property in Administration, Attributes. */
async function define(page: Page, step: string, key: string, label: string, type?: string) {
  await expectStep(page, 'attributes', step);
  await page.getByRole('button', { name: 'New attribute' }).click();
  const dialog = page.getByRole('alertdialog');
  await expect(dialog).toBeVisible();
  await typeInto(field(dialog, 'Key'), key);
  await typeInto(field(dialog, 'Label'), label);
  if (type) await choose(page, /^Type/, type);
  await page.waitForTimeout(500);
  await dialog.getByRole('button', { name: 'Save', exact: true }).click();
  await expect(dialog).toBeHidden();
}

test('chapter 14: custom product properties', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'attributes', 'intro');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('admin', async () => {
    await next(page);
    await railTo(page, 'Administration');
    await page.getByRole('button', { name: 'Attributes', exact: true }).click();
    await expectStep(page, 'attributes', 'relays');
  }, 2000);
  await r.beat('define', async () => {
    await define(page, 'relays', 'relay_count', 'Relays');
    await expectStep(page, 'attributes', 'fets');
  }, 800);
  // Off camera: the ones that go the same way; the last of them is shown.
  await define(page, 'fets', 'fet_count', 'FETs');
  await define(page, 'digitalInputs', 'digital_inputs', 'Digital inputs');
  await define(page, 'analog420', 'analog_4_20ma_inputs', '4-20 mA analog inputs');
  await r.beat('more', async () => {
    await define(page, 'rs485Ports', 'rs485_ports', 'RS-485 ports');
    await expectStep(page, 'attributes', 'i2cBus');
  }, 1200);
  await r.beat('bus', async () => {
    await define(page, 'i2cBus', 'i2c_bus', 'I2C peripheral bus', 'Yes/No');
    await expectStep(page, 'attributes', 'licensedOutputs');
  }, 800);
  await define(page, 'licensedOutputs', 'licensed_outputs_tier', 'Licensed outputs tier');
  await expectStep(page, 'attributes', 'openController');
  await railTo(page, 'Products');
  await typeInto(field(page, 'Search'), 'PLC-BASE');
  await r.beat('product', async () => {
    await page.getByRole('button', { name: /^PLC-BASE Standard PLC/ }).click();
    await expectStep(page, 'attributes', 'suitabilityTab');
    await page.waitForTimeout(800);
    await page.getByRole('tab', { name: 'Suitability' }).click();
  }, 2500);
  await next(page);
  await expectStep(page, 'attributes', 'fillProperties');
  await typeInto(field(page, 'Relays'), '4');
  await typeInto(field(page, 'FETs'), '6');
  await typeInto(field(page, 'Digital inputs'), '8');
  await typeInto(field(page, '4-20 mA analog inputs'), '2');
  await typeInto(field(page, 'RS-485 ports'), '2');
  await r.beat('fill', async () => {
    await choose(page, /^I2C peripheral bus/, 'Yes');
    await typeInto(field(page, 'Licensed outputs tier'), '10');
  }, 1000);
  await r.beat('saved', async () => {
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'attributes', 'done');
  }, 4000);
  await r.cut({ last: true });
});
