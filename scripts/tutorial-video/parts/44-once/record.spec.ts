import { expect, type Locator, test } from '@playwright/test';
import { choose, expectStep, field, overviewTab, railTo, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 44: write it once', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
  /** Text in one go: key by key takes longer than the line. */
  const write = async (box: Locator, text: string) => {
    await box.click();
    await page.waitForTimeout(600);
    await page.keyboard.insertText(text);
    await expect(box).toHaveValue(text, { timeout: 3_000 }).catch(() => typeInto(box, text));
  };
  const openTicket = async (subject: string) => {
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await button('All').click();
    await page.getByRole('button', { name: subject }).first().click();
  };
  await expectStep(page, 'once', 'open');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await railTo(page, 'Knowledge base');
    await page.waitForTimeout(1200);
    await button('New article').click();
    await expectStep(page, 'once', 'write');
  }, 1200);
  await r.beat('write', async () => {
    await choose(page, /Audience/, 'Customer portal');
    await write(field(page, 'Title'), 'My conveyor has stopped');
    await write(field(page, /^Text/), 'Release the red button. Remove what is stuck. Switch it off and on again.');
    await page.waitForTimeout(800);
    await button('Save').click();
    await expectStep(page, 'once', 'translate');
  }, 1500);
  await r.beat('translate', async () => {
    await page.getByRole('tab', { name: 'Nederlands' }).click();
    await page.waitForTimeout(800);
    await write(field(page, 'Title'), 'Mijn transportband staat stil');
    await write(field(page, /^Text/), 'Draai de rode knop los. Haal weg wat klem zit. Zet hem uit en weer aan.');
    await page.waitForTimeout(800);
    await button('Save').click();
    await expectStep(page, 'once', 'publish');
  }, 1500);
  await r.beat('publish', async () => {
    await button('Publish').click();
    await expectStep(page, 'once', 'insert');
  }, 2000);
  await r.beat('insert', async () => {
    await openTicket('Conveyor stopped');
    await expect(button('Insert text')).toBeVisible();
    await page.waitForTimeout(3000);
    await button('Insert text').click();
    await expectStep(page, 'once', 'send');
  }, 1000);
  await r.beat('send', async () => {
    await page.waitForTimeout(3500);
    await button('Send').click();
    await expectStep(page, 'once', 'next');
  }, 1500);
  await r.beat('next', async () => {
    await button('Let the mail arrive').click();
    await expectStep(page, 'once', 'find');
  }, 1500);
  await r.beat('again', async () => {
    await openTicket('Transportband start niet');
    await expect(button('Insert text')).toBeVisible();
    await page.waitForTimeout(2000);
    await button('Insert text').click();
    await expectStep(page, 'once', 'done');
  }, 4000);
  await r.beat('done', async () => {}, 4000);
  await r.cut({ last: true });
});
