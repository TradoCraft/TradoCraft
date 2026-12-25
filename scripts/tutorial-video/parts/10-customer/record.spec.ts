import { expect, test } from '@playwright/test';
import { choose, expectStep, field, next, overviewTab, railTo, typeInto } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 10: a new customer writes in', async () => {
  const r = await Recorder.open();
  const { page } = r;
  await expectStep(page, 'customer', 'mail1');
  await r.roll();
  await r.beat('start', async () => {}, 2500);
  await r.beat('mail', async () => {
    await page.waitForTimeout(2000);
    await page.getByRole('button', { name: 'Simulate customer e-mail' }).click();
    await expectStep(page, 'customer', 'openHelpdesk');
  }, 1200);
  await r.beat('helpdesk', async () => {
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await expectStep(page, 'customer', 'openTicket');
    await page.getByRole('button', { name: 'All', exact: true }).click(); // the new ticket is unassigned
    await expect(page.getByRole('button', { name: /Maya Okafor/ }).first()).toBeVisible();
  }, 2000);
  await r.beat('ticket', async () => {
    await page.getByRole('button', { name: /Maya Okafor/ }).first().click();
    await expectStep(page, 'customer', 'reply');
  }, 3000);
  await r.beat('reply', async () => {
    await typeInto(field(page, 'Message'), 'Thank you Maya. Could you send us your company name, VAT number and address?');
  }, 1200);
  await r.beat('sent', async () => {
    await page.getByRole('button', { name: 'Send', exact: true }).click();
    await expectStep(page, 'customer', 'mail2');
  }, 2500);
  await r.beat('answer', async () => {
    await page.getByRole('button', { name: 'Simulate customer e-mail' }).click();
    await expectStep(page, 'customer', 'readDetails');
    await expect(page.getByText(/Our company details/)).toBeVisible();
  }, 3000);
  await r.beat('create', async () => {
    await next(page);
    await expectStep(page, 'customer', 'createCustomer');
    await page.getByRole('button', { name: 'New customer' }).click();
    await typeInto(field(page, 'Code'), 'TUT-CUST');
  }, 300);
  // Between two beats the film is left out: the rest of the form is only typing.
  await typeInto(field(page, 'Name'), 'Brightwheel Logistics BV');
  await typeInto(field(page, 'VAT number'), 'BE0123456749');
  await typeInto(field(page, 'Street'), 'Voorbeeldlaan 12');
  await typeInto(field(page, 'Postal code'), '9000');
  await typeInto(field(page, 'City'), 'Gent');
  await r.beat('zone', async () => {
    await choose(page, /^Price zone/, /TUT-EXPORT/);
  }, 2000);
  await r.beat('linked', async () => {
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'customer', 'done');
  }, 5000);
  await r.cut();
});
