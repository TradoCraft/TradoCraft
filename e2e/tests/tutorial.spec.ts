import { APIRequestContext, Browser, expect, Page, test } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';
import { API_PORT } from '../playwright.config';
import { boot, chanceCard, choose, dragChance, dragWorkUp, dump, drawSignature, expectStep, field, fillClosure, fillForecast, fillWorkCentre, fillWorkStep, findSlotOnThatDay, moveToBench, next, openApp, overviewTab, pickAccount, pickLaterMonth, railTo, scan, searchPick, seen, startNextChapter, takeMeThere, typeInto } from './flutter';

const api = `http://127.0.0.1:${API_PORT}/api/v1`;
const headers = { 'x-dev-user': 'admin@example.com' };

async function tutorialTicket(request: APIRequestContext) {
  const response = await request.get(`${api}/tickets`, { headers, params: { q: 'CONV-BELT-1M' } });
  await expect(response).toBeOK();
  const matches = (await response.json()).items.filter(
    (item: { contact_email: string }) => item.contact_email === 'maya.okafor@example.test',
  );
  expect(matches).toHaveLength(1);
  return matches[0];
}

/** Whether a Typst binary can be found (TYPST_BIN or on PATH); the server needs it for PDFs. */
function typstAvailable(): boolean {
  const names = process.platform === 'win32' ? ['typst.exe'] : ['typst'];
  const dirs = (process.env.PATH ?? '').split(path.delimiter);
  return [process.env.TYPST_BIN, ...dirs.flatMap((d) => names.map((n) => path.join(d, n)))].some((p) => p && fs.existsSync(p));
}

/** Adds a product to the supplier's price list through the "Add product" dialog. */
async function addSupplierPrice(page: Page, code: string, price: number, leadDays: number, moq: number) {
  await page.getByRole('button', { name: 'Add product' }).click();
  await searchPick(page, 'Product', code, new RegExp(`^${code} ·`));
  await typeInto(field(page, 'Unit price'), String(price));
  await typeInto(field(page, 'Lead time (days)'), String(leadDays));
  await typeInto(field(page, 'Min. order qty'), String(moq));
  await page.getByRole('button', { name: 'Save' }).click();
}

/** Picks a view in the segmented control at the top of a page. */
const segment = (page: Page, name: string) => page.getByRole('radio', { name, exact: true }).or(page.getByRole('button', { name, exact: true })).first().click();

/** Picks a financial report. */
const reportChip = (page: Page, name: string) =>
  page.getByRole('checkbox', { name }).or(page.getByRole('radio', { name })).or(page.getByRole('button', { name })).first().click();

/** Takes the nth time that Find a time offers in the meeting form. */
async function findTime(page: Page, nth: number) {
  await page.getByRole('button', { name: 'Find a time', exact: true }).click();
  await page.getByRole('checkbox', { name: /\d\d:\d\d–\d\d:\d\d$/ }).nth(nth).click();
}

/** Presses Next on the narrator card over the calendar, which has a Next button of its own (the next week). */
async function cardNext(page: Page) {
  const button = page.getByRole('button', { name: 'Next', exact: true });
  await expect(button).toHaveCount(2);
  await button.last().click();
}

/** Opens the meeting of the story from the week it is in. */
async function openMeeting(page: Page, startsAt: string) {
  // The days since 1970 of the Monday before a moment, in the zone of the calendar.
  const monday = (d: Date) => {
    const day = Date.parse(d.toLocaleDateString('en-CA', { timeZone: 'Europe/Brussels' })) / 86_400_000;
    return day - ((day + 3) % 7);
  };
  const name = (day: number) => new Date(day * 86_400_000).toLocaleDateString('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' });
  const last = monday(new Date(startsAt));
  for (let week = monday(new Date()); ; week += 7) {
    // The week has to be on the screen: before that, the only Next button is that of the narrator card.
    await seen(page, `${name(week)} – ${name(week + 6)}, `);
    if (week >= last) break;
    await page.getByRole('button', { name: 'Next', exact: true }).first().click();
  }
  await page.getByRole('button', { name: /Installation at Brightwheel/ }).first().click();
}

/** Adds prices from 1 and from 25 pieces, starting today or in a later month, in the open window. */
async function newPrices(page: Page, months: number, prices: string[]) {
  await page.getByRole('button', { name: 'New prices from a date', exact: true }).click();
  await page.getByRole('button', { name: /^Prices start on/ }).click();
  if (months > 0) await pickLaterMonth(page, months, 0);
  await page.getByRole('button', { name: 'OK', exact: true }).click();
  await page.getByRole('button', { name: 'Add a quantity break', exact: true }).click();
  for (const [i, quantity] of ['1', '25'].entries()) {
    await typeInto(field(page, 'From quantity').nth(i), quantity);
    await typeInto(field(page, 'Unit price').nth(i), prices[i]);
  }
  await page.getByRole('button', { name: 'Save', exact: true }).last().click();
}

/** Books a goods receipt on the open purchase order into warehouse location MAIN: `qty` of every line. */
async function receiveGoods(page: Page, qty: number) {
  await page.getByRole('button', { name: /Receive goods/ }).first().click();
  const dialog = page.getByRole('alertdialog');
  await expect(dialog).toBeVisible();
  await choose(page, /^Destination location/, /MAIN/);
  for (let i = 0; i < 3; i++) await typeInto(field(page, 'Quantity to receive').nth(i), String(qty));
  await dialog.getByRole('button', { name: 'Receive goods' }).click();
  await expect(dialog).toBeHidden();
}

/** The browser after a chapter, for the test that goes on from it. Playwright empties this folder before a run. */
const browserState = (chapter: number) => path.join(test.info().project.outputDir, `tutorial-after-${chapter}.json`);

/** Keeps the browser after a chapter for the next test. */
async function saveBrowser(page: Page, chapter: number) {
  // The app saves the progress a moment after the step.
  await page.waitForTimeout(2000);
  await page.context().storageState({ path: browserState(chapter), indexedDB: true });
}

/** Opens the app as the test before left it after a chapter, and resumes the tutorial. */
async function goOnAfter(browser: Browser, chapter: number) {
  test.skip(!fs.existsSync(browserState(chapter)), `goes on where the test that ends with chapter ${chapter} stops`);
  const context = await browser.newContext({ storageState: browserState(chapter) });
  const page = await context.newPage();
  await openApp(page);
  // After a reload the tutorial is paused.
  await page.getByRole('button', { name: 'Resume' }).click();
  return page;
}

/** The invoice of the story, as the server has it. */
async function storyInvoice(request: APIRequestContext) {
  const list = await request.get(`${api}/customer-invoices`, { headers, params: { kind: 'invoice' } });
  await expect(list).toBeOK();
  const all = await list.json();
  expect(all).toHaveLength(1);
  return all[0];
}

test('the whole tutorial, chapter by chapter', async ({ page, request }) => {
  // The tutorial environment starts without a warehouse: chapter 3 teaches creating one (MAIN, with its
  // location MAIN), and the goods are received into it. The database is recreated on every run.
  await boot(page);
  await page.getByRole('button', { name: 'Start the tutorial' }).click();

  await test.step('chapter 0: welcome', async () => {
    await expectStep(page, 'welcome', 'banner');
    await next(page);
    await expectStep(page, 'welcome', 'tabs');
    await next(page);
    await expectStep(page, 'welcome', 'controls');
    await next(page);
    await expectStep(page, 'welcome', 'menu');
    await next(page);
    await expectStep(page, 'welcome', 'products');
    await expect(page.getByText('Menu path · Switch application › Master data › Products')).toBeVisible();
    await takeMeThere(page);
    await expect(page.getByText('Tutorial shortcut · Switch application › Master data › Products')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Start next chapter' })).toBeVisible();
    await page.getByRole('button', { name: 'Start next chapter' }).click();
  });

  await test.step('chapter 1: conveyor belts & motors', async () => {
    await expectStep(page, 'conveyors', 'motor1p');
    for (const [step, code, name, type] of [
      ['motor1p', 'MOT-1P-037', 'Single-Phase AC Motor', 'purchased'],
      ['motor', 'MOT-3P-055', '3-Phase AC Motor', 'purchased'],
      ['vfd', 'VFD-3P-055', 'Variable Frequency Drive', 'purchased'],
      ['conveyor', 'CONV-BELT-1M', 'Conveyor Belt Assembly', 'manufactured'],
    ] as const) {
      await expectStep(page, 'conveyors', step);
      await page.getByRole('button', { name: 'New product' }).click();
      await typeInto(field(page, 'Code'), code);
      await typeInto(field(page, 'Name'), name);
      if (type === 'manufactured') {
        await choose(page, 'Type purchased', 'manufactured');
        await expect(page.getByRole('button', { name: 'Type manufactured' })).toBeVisible();
      }
      await page.getByRole('button', { name: 'Save' }).click();
    }
    await expectStep(page, 'conveyors', 'openConveyor');
    await page.getByRole('button', { name: /^CONV-BELT-1M Conveyor Belt Assembly/ }).click();
    await expectStep(page, 'conveyors', 'svgPreview');
    await next(page);
    await expectStep(page, 'conveyors', 'bomTab');
    await page.getByRole('tab', { name: 'Bill of materials' }).click();
    await next(page);
    await expectStep(page, 'conveyors', 'revision');
    await page.getByRole('button', { name: 'New revision' }).click();
    await expectStep(page, 'conveyors', 'lines');
    await expect(page.getByRole('button', { name: /Save draft/ })).toBeVisible();
    await dump(page, 'bom-draft');
    for (const code of ['MOT-3P-055', 'VFD-3P-055']) {
      await searchPick(page, 'Add component', code, new RegExp(`^${code} ·`));
    }
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'conveyors', 'activate');
    await page.getByRole('button', { name: 'Activate' }).click();
    await expectStep(page, 'conveyors', 'done');
    await page.getByRole('button', { name: 'Next', exact: true }).click();
    await expect(page.getByRole('button', { name: 'Start next chapter' })).toBeVisible();
    await page.getByRole('button', { name: 'Start next chapter' }).click();
  });

  await test.step('chapter 2: PLCs, parallel licensing & network', async () => {
    await expectStep(page, 'plc', 'base');
    await overviewTab(page);
    for (const [step, code, name, type] of [
      ['base', 'PLC-BASE', 'Standard PLC (10 Outputs)', 'purchased'],
      ['lic30', 'PLC-LIC-30', 'PLC 30-Output Parallel License', 'service'],
      ['lic50', 'PLC-LIC-50', 'PLC 50-Output Parallel License', 'service'],
      ['lic100', 'PLC-LIC-100', 'PLC 100-Output Parallel License', 'service'],
      ['expansion', 'PLC-EXP-RS485', 'RS-485 I/O Expansion Module', 'purchased'],
      ['master', 'PLC-MASTER', 'Master Network Controller', 'purchased'],
    ] as const) {
      await expectStep(page, 'plc', step);
      await page.getByRole('button', { name: 'New product' }).click();
      await typeInto(field(page, 'Code'), code);
      await typeInto(field(page, 'Name'), name);
      if (type !== 'purchased') {
        await choose(page, 'Type purchased', type);
      }
      await page.getByRole('button', { name: 'Save' }).click();
    }
    await expectStep(page, 'plc', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 3: RS-485 displays & I2C peripherals', async () => {
    await expectStep(page, 'displays', 'display');
    for (const [step, code, name] of [
      ['display', 'DISP-RS485', 'RS-485 Operator Display'],
      ['swipe', 'MOD-I2C-SWIPE', 'I2C Swipe Card Reader'],
      ['temp', 'SENS-I2C-TEMP', 'I2C Temperature Sensor'],
    ] as const) {
      await expectStep(page, 'displays', step);
      await page.getByRole('button', { name: 'New product' }).click();
      await typeInto(field(page, 'Code'), code);
      await typeInto(field(page, 'Name'), name);
      await page.getByRole('button', { name: 'Save' }).click();
    }
    await expectStep(page, 'displays', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 4: sensors & PowerFET devices', async () => {
    await expectStep(page, 'sensors', 'ir');
    for (const [step, code, name] of [
      ['ir', 'SENS-IR-24V', 'IR Photoelectric Sensor'],
      ['analog', 'SENS-420MA', '4-20 mA Analog Sensor'],
      ['pusher', 'SOL-PUSH', 'PowerFET Solenoid Pusher'],
      ['labeler', 'SOL-LABEL', 'PowerFET Label Stamper'],
    ] as const) {
      await expectStep(page, 'sensors', step);
      await page.getByRole('button', { name: 'New product' }).click();
      await typeInto(field(page, 'Code'), code);
      await typeInto(field(page, 'Name'), name);
      await page.getByRole('button', { name: 'Save' }).click();
    }
    await expectStep(page, 'sensors', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 2: suppliers and price lists', async () => {
    await expectStep(page, 'suppliers', 'open');
    await railTo(page, 'Purchasing');
    await expectStep(page, 'suppliers', 'supplierA');
    for (const [step, code, name] of [
      ['supplierA', 'TUT-SUP-A', 'Voltaic Drives Ltd'],
      ['supplierB', 'TUT-SUP-B', 'Ironbridge Frames'],
    ] as const) {
      await expectStep(page, 'suppliers', step);
      await page.getByRole('button', { name: /New supplier/ }).click();
      await typeInto(field(page, 'Code'), code);
      await typeInto(field(page, 'Name'), name);
      await page.getByRole('button', { name: 'Save' }).click();
      // Saving opens the new supplier; go back to the list.
      await expect(page.getByRole('button', { name: 'Add product' })).toBeVisible();
      if (step === 'supplierA') await overviewTab(page); // back to the list
    }
    await expectStep(page, 'suppliers', 'openA');
    await takeMeThere(page); // the supplier's own screen
    for (const [step, code, price, lead, moq] of [
      ['priceMotor', 'MOT-3P-055', 120, 14, 5],
      ['priceFrame', 'VFD-3P-055', 45, 10, 5],
      ['priceController', 'PLC-BASE', 30, 7, 5],
    ] as const) {
      await expectStep(page, 'suppliers', step);
      await addSupplierPrice(page, code, price, lead, moq);
    }
    await expectStep(page, 'suppliers', 'openB');
    await takeMeThere(page);
    await expectStep(page, 'suppliers', 'priceMotorB');
    await addSupplierPrice(page, 'MOT-3P-055', 135, 5, 1);
    await expectStep(page, 'suppliers', 'done');
    await next(page);
    await expect(page.getByRole('button', { name: 'Start next chapter' })).toBeVisible();
    await page.getByRole('button', { name: 'Start next chapter' }).click();
  });

  await test.step('chapter 3: purchase orders and goods receipt', async () => {
    await expectStep(page, 'buying', 'open');
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await page.getByRole('button', { name: 'Purchase orders' }).click();
    await expectStep(page, 'buying', 'order');
    await page.getByRole('button', { name: /New purchase order/ }).click();
    await searchPick(page, 'Supplier', 'TUT-SUP-A', /Voltaic Drives/);
    // The goods picker lists the supplier's price list as rows with a checkbox (no accessible name) and a
    // quantity box. Typing a quantity above zero ticks the row, so narrow the list with the filter box and
    // type 30 into the one remaining row's Quantity (the first one: "Other products" comes below the list).
    for (const code of ['MOT-3P-055', 'VFD-3P-055', 'PLC-BASE']) {
      await typeInto(field(page, 'Filter goods'), code);
      await typeInto(field(page, 'Quantity').first(), '30');
    }
    await dump(page, 'po-filled');
    await page.getByRole('button', { name: 'Save' }).click();
    // Saving opens the order, which completes the "open the order" step by itself.
    await expectStep(page, 'buying', 'approve');
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'buying', 'send');
    await page.getByRole('button', { name: 'Send', exact: true }).click();
    await expectStep(page, 'buying', 'openWarehouses');
    await railTo(page, 'Stock');
    await page.getByRole('button', { name: 'Warehouses', exact: true }).click();
    await expectStep(page, 'buying', 'warehouse');
    await page.getByRole('button', { name: 'New warehouse' }).click();
    await typeInto(field(page, 'Code'), 'MAIN');
    await typeInto(field(page, 'Name'), 'Main warehouse');
    await page.getByRole('button', { name: 'Save' }).click();
    // The new warehouse brings its location MAIN; the step after it sends us back to the order.
    await expectStep(page, 'buying', 'receivePart');
    await takeMeThere(page);
    await receiveGoods(page, 10);
    await expectStep(page, 'buying', 'receiveRest');
    await receiveGoods(page, 20);
    await expectStep(page, 'buying', 'stock');
    await railTo(page, 'Stock');
    await expectStep(page, 'buying', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 4: supplier invoices', async () => {
    await expectStep(page, 'invoices', 'openOrder');
    await takeMeThere(page);
    await expectStep(page, 'invoices', 'create');
    await page.getByRole('button', { name: /Create supplier invoice/ }).click();
    await page.waitForTimeout(1000);
    await dump(page, 'inv-dialog');
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-001');
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'invoices', 'match');
    await page.waitForTimeout(1000);
    await dump(page, 'inv-page');
    await next(page);
    await expectStep(page, 'invoices', 'approve');
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'invoices', 'second');
    await railTo(page, 'Finance');
    await overviewTab(page);
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: /New supplier invoice|New invoice/ }).first().click();
    await searchPick(page, 'Supplier', 'TUT-SUP-A', /Voltaic Drives/);
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-002');
    await typeInto(field(page, 'Description'), 'Motors');
    await typeInto(field(page, 'Quantity'), '10');
    await typeInto(field(page, 'Unit price'), '150');
    await page.getByRole('button', { name: 'Save' }).click();
    // Saving opens the invoice, which completes "open invoice TUT-INV-002".
    await expectStep(page, 'invoices', 'mismatch');
    await next(page);
    await expectStep(page, 'invoices', 'dispute');
    await page.getByRole('button', { name: 'Dispute' }).click();
    await page.waitForTimeout(800);
    await dump(page, 'dispute-dialog');
    await typeInto(page.getByRole('alertdialog').getByRole('textbox').first(), 'price does not match the agreement');
    await page.getByRole('alertdialog').getByRole('button', { name: 'Dispute' }).click();
    await expectStep(page, 'invoices', 'tolerances');
    await railTo(page, 'Finance');
    await overviewTab(page);
    await page.getByRole('button', { name: 'Settings' }).click();
    await next(page);
    await expectStep(page, 'invoices', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 5: production', async () => {
    await expectStep(page, 'manufacturing', 'openDivisions');
    await railTo(page, 'Production');
    await overviewTab(page);
    await takeMeThere(page);
    await expectStep(page, 'manufacturing', 'division');
    await page.getByRole('button', { name: 'Add division' }).click();
    await page.waitForTimeout(1000);
    await typeInto(field(page, 'Code'), 'TUT-ASM');
    await typeInto(field(page, 'Name'), 'Tutorial assembly');
    await page.getByRole('checkbox', { name: 'Admin User' }).click();
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'manufacturing', 'queue');
    await takeMeThere(page);
    await expectStep(page, 'manufacturing', 'release');
    await page.getByRole('button', { name: /Build for stock/ }).click();
    await searchPick(page, 'Product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await typeInto(field(page, 'Quantity'), '5');
    await page.getByRole('button', { name: 'Release to production' }).click();
    await expectStep(page, 'manufacturing', 'assign');
    await choose(page, /^Division/, /Tutorial assembly/);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'manufacturing', 'start');
    await page.getByRole('button', { name: 'Start', exact: true }).click();
    await expectStep(page, 'manufacturing', 'complete');
    await page.getByRole('button', { name: 'Complete', exact: true }).click();
    await page.waitForTimeout(1000);
    // Chapter 3 created the warehouse, so the warehouse step is skipped; the finished carts go into MAIN.
    await choose(page, /^Put into/, /MAIN/);
    await page.getByRole('alertdialog').getByRole('button', { name: 'Complete' }).click();
    await expectStep(page, 'manufacturing', 'stock');
    await railTo(page, 'Stock');
    await expectStep(page, 'manufacturing', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 6: price zones and prices', async () => {
    await expectStep(page, 'prices', 'openAdmin');
    await railTo(page, 'Administration');
    await overviewTab(page);
    await expectStep(page, 'prices', 'zone');
    await page.getByRole('button', { name: 'Price zones' }).click();
    await page.waitForTimeout(1500);
    await page.getByRole('button', { name: 'New price zone' }).click();
    await typeInto(field(page, 'Code'), 'TUT-EXPORT');
    await typeInto(field(page, 'Name'), 'Export zone');
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'prices', 'openCart');
    await takeMeThere(page);
    await expectStep(page, 'prices', 'priceExport');
    await page.getByRole('tab', { name: 'Prices' }).click(); // the product page keeps the tab it was left on
    await page.getByRole('button', { name: /New price/ }).click();
    await typeInto(field(page, 'TUT-EXPORT'), '1450');
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'prices', 'priceHome');
    await page.getByRole('button', { name: /New price/ }).click();
    await typeInto(field(page, 'Z1'), '1200');
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'prices', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 7: a new customer writes in', async () => {
    await expectStep(page, 'customer', 'mail1');
    await page.getByRole('button', { name: 'Simulate customer e-mail' }).click();
    await expectStep(page, 'customer', 'openHelpdesk');
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await expectStep(page, 'customer', 'openTicket');
    await page.getByRole('button', { name: 'All', exact: true }).click(); // the new ticket is unassigned
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: /Maya Okafor|quotation/i }).first().click();
    await expectStep(page, 'customer', 'reply');
    await typeInto(field(page, 'Message'), 'Thank you Maya. Could you send us your company name, VAT number and address?');
    await page.getByRole('button', { name: 'Send', exact: true }).click();
    await expectStep(page, 'customer', 'mail2');
    await page.getByRole('button', { name: 'Simulate customer e-mail' }).click();
    await expectStep(page, 'customer', 'readDetails');
    await expect(page.getByText(/Our company details/)).toBeVisible();
    await next(page);
    await expectStep(page, 'customer', 'createCustomer');
    await page.getByRole('button', { name: 'New customer' }).click();
    await typeInto(field(page, 'Code'), 'TUT-CUST');
    await typeInto(field(page, 'Name'), 'Brightwheel Logistics BV');
    await typeInto(field(page, 'VAT number'), 'BE0123456749');
    await typeInto(field(page, 'Street'), 'Voorbeeldlaan 12');
    await typeInto(field(page, 'Postal code'), '9000');
    await typeInto(field(page, 'City'), 'Gent');
    await choose(page, /^Price zone/, /TUT-EXPORT/);
    await page.getByRole('button', { name: 'Save' }).click();
    await expectStep(page, 'customer', 'done');
    const customers = await request.get(`${api}/customers`, { headers, params: { q: 'TUT-CUST' } });
    await expect(customers).toBeOK();
    const customer = (await customers.json()).items.find((item: { code: string }) => item.code === 'TUT-CUST');
    expect(customer).toBeDefined();
    expect((await tutorialTicket(request)).customer_id).toBe(customer.id);
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 8: the quotation', async () => {
    await expectStep(page, 'quotation', 'openQuotations');
    await railTo(page, 'Quotations');
    await overviewTab(page);
    await expectStep(page, 'quotation', 'create');
    await page.getByRole('button', { name: /New quotation/ }).click();
    await searchPick(page, 'Customer', 'Brightwheel', /Brightwheel/);
    await searchPick(page, 'Add product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await typeInto(field(page, 'Quantity'), '8');
    await expect(page.getByText('11.600,00').first()).toBeVisible();
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'quotation', 'lead');
    await typeInto(field(page, 'Notes'), 'Delivery about 3 weeks after order.');
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'quotation', 'send');
    await page.getByRole('button', { name: 'Mark as sent' }).click();
    await expectStep(page, 'quotation', 'pdf');
    // The PDF button needs the Typst binary on the server; the step is explanation only, so it is not pressed.
    await next(page);
    await expectStep(page, 'quotation', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 9: a change, an order and production', async () => {
    await expectStep(page, 'change', 'mail3');
    await page.getByRole('button', { name: 'Simulate customer e-mail' }).click();
    await expectStep(page, 'change', 'openQuote');
    await takeMeThere(page);
    await expectStep(page, 'change', 'revise');
    await page.getByRole('button', { name: 'New revision' }).click();
    await page.getByRole('button', { name: 'Keep agreed prices' }).click();
    await expectStep(page, 'change', 'edit');
    await typeInto(field(page, 'Quantity'), '10');
    await expect(page.getByText('14.500,00').first()).toBeVisible();
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'change', 'send');
    await page.getByRole('button', { name: 'Mark as sent' }).click();
    await expectStep(page, 'change', 'accept');
    await page.getByRole('button', { name: 'Accepted' }).click();
    await expectStep(page, 'change', 'convert');
    await page.getByRole('button', { name: 'Convert to order' }).click();
    await typeInto(field(page, 'Customer reference'), 'TUT-PO-1');
    await page.getByRole('alertdialog').getByRole('button', { name: 'OK' }).click();
    // Converting opens the order, which completes "open the order" by itself.
    await expectStep(page, 'change', 'sendOrder');
    await page.getByRole('button', { name: /Send order confirmation/ }).click();
    if (!typstAvailable()) {
      // The confirmation PDF is made by the Typst binary; without it the server refuses this step and the
      // tutorial cannot go on (the step says so itself). Never let CI pass a walk that stopped here.
      const why = 'no typst on PATH (or TYPST_BIN): the tutorial cannot get past "Send order confirmation"';
      if (process.env.CI) throw new Error(why);
      test.skip(true, why);
    }
    await page.getByRole('alertdialog').getByRole('button', { name: 'Send' }).click();
    await expectStep(page, 'change', 'confirm');
    await page.getByRole('button', { name: 'Confirm on behalf of customer' }).click();
    await typeInto(page.getByRole('alertdialog').getByRole('textbox').first(), 'confirmed by e-mail');
    await page.getByRole('alertdialog').getByRole('button', { name: 'OK' }).click();
    await expectStep(page, 'change', 'release');
    await railTo(page, 'Production');
    await overviewTab(page);
    await page.getByRole('button', { name: 'To release' }).click();
    await page.getByRole('button', { name: 'Release to production' }).first().click();
    await expectStep(page, 'change', 'start');
    await page.getByRole('button', { name: 'Start', exact: true }).click();
    await expectStep(page, 'change', 'complete');
    await page.getByRole('button', { name: 'Complete', exact: true }).click();
    await choose(page, /^Put into/, /MAIN/);
    await page.getByRole('alertdialog').getByRole('button', { name: 'Complete' }).click();
    await expectStep(page, 'change', 'ready');
    await next(page);
    await expectStep(page, 'change', 'stock');
    await railTo(page, 'Production');
    await overviewTab(page);
    await page.getByRole('button', { name: /Build for stock/ }).click();
    await searchPick(page, 'Product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await typeInto(field(page, 'Quantity'), '4');
    await page.getByRole('button', { name: 'Release to production' }).click();
    await expectStep(page, 'change', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 10: working a helpdesk ticket', async () => {
    const ticket = await tutorialTicket(request);
    const note = 'Maya wants a quotation for 8 carts.';
    const timeNote = 'Read the request and replied';

    // The ticket of chapter 7 exists, so the "needs" step is skipped.
    await expectStep(page, 'helpdesk', 'note');
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await page.getByRole('button', { name: 'All', exact: true }).click();
    await page.getByRole('button', { name: ticket.subject }).click();
    await page.getByRole('button', { name: 'Internal note' }).click();
    await typeInto(field(page, 'Internal note'), note);
    await page.getByRole('button', { name: 'Add note', exact: true }).click();
    await expectStep(page, 'helpdesk', 'tag');
    await typeInto(field(page, 'Add tag'), 'quotation');
    await page.getByRole('button', { name: 'Add', exact: true }).click();
    await expectStep(page, 'helpdesk', 'time');
    await page.getByRole('button', { name: 'Log time' }).click();
    await typeInto(field(page, 'Minutes'), '15');
    await typeInto(field(page, 'Note'), timeNote);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'helpdesk', 'escalate');
    await expect(page.getByText(/Shortcut: Alt\+Shift\+E/)).toBeVisible();
    await page.getByRole('button', { name: 'Show control', exact: true }).click();
    await expect(page.getByRole('button', { name: 'Show instructions', exact: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Escalate', exact: true })).toBeInViewport();
    await page.getByRole('button', { name: 'Show instructions', exact: true }).click();
    await page.getByRole('button', { name: 'Pause', exact: true }).click();
    await page.keyboard.press('Alt+Shift+E');
    await expect(page.getByRole('alertdialog')).toBeVisible();
    await choose(page, /^Escalate to/, /Support Agent/);
    await typeInto(field(page, 'Reason (required)'), 'Needs a second pair of eyes on the delivery time.');
    await page.getByRole('button', { name: 'Escalate', exact: true }).last().click();
    await expect(page.getByRole('alertdialog')).toBeHidden();
    await page.getByRole('button', { name: 'Resume', exact: true }).click();
    await expectStep(page, 'helpdesk', 'tour');
    await takeMeThere(page);
    await next(page);
    await expectStep(page, 'helpdesk', 'done');
    await next(page);
    await expect(page.getByText('Chapter Working a ticket complete', { exact: true })).toBeVisible();

    // Verify saved business outcomes independently of the narrator's progress.
    const savedTicket = await request.get(`${api}/tickets/${ticket.id}`, { headers });
    await expect(savedTicket).toBeOK();
    const detail = await savedTicket.json();
    expect(detail.articles).toEqual(expect.arrayContaining([expect.objectContaining({ kind: 'note', body: note })]));
    expect(detail.ticket.tags).toContain('quotation');
    expect(detail.ticket.escalated_at).toEqual(expect.any(String));

    const timeEntries = await request.get(`${api}/tickets/${ticket.id}/time-entries`, { headers });
    await expect(timeEntries).toBeOK();
    expect((await timeEntries.json()).items).toEqual(
      expect.arrayContaining([expect.objectContaining({ minutes: 15, note: timeNote })]),
    );
    await startNextChapter(page);
  });

  await test.step('chapter 11: custom product properties', async () => {
    // PLC-BASE was created in chapter 1, so `needs` is skipped automatically.
    await expectStep(page, 'attributes', 'intro');
    await next(page);
    await expectStep(page, 'attributes', 'openAdmin');
    await railTo(page, 'Administration');
    await page.getByRole('button', { name: 'Attributes', exact: true }).click();

    for (const [step, key, label, kind] of [
      ['relays', 'relay_count', 'Relay outputs', 'Number'],
      ['fets', 'fet_count', 'PowerFET outputs', 'Number'],
      ['digitalInputs', 'digital_inputs', 'Digital inputs', 'Number'],
      ['analog420', 'analog_4_20ma_inputs', '4-20 mA analog inputs', 'Number'],
      ['rs485Ports', 'rs485_ports', 'RS-485 ports', 'Number'],
      ['i2cBus', 'i2c_bus', 'I2C peripheral bus', 'Yes/No'],
      ['licensedOutputs', 'licensed_outputs_tier', 'Licensed outputs tier', 'Number'],
    ] as const) {
      await expectStep(page, 'attributes', step);
      await page.getByRole('button', { name: 'New attribute' }).click();
      const dialog = page.getByRole('alertdialog');
      await expect(dialog).toBeVisible();
      await typeInto(field(dialog, 'Key'), key);
      await typeInto(field(dialog, 'Label'), label);
      if (kind !== 'Number') {
        await choose(page, /^Type/, kind);
      }
      await dialog.getByRole('button', { name: 'Save', exact: true }).click();
      await expect(dialog).toBeHidden();
    }

    await expectStep(page, 'attributes', 'openController');
    await railTo(page, 'Products');
    await typeInto(field(page, 'Search'), 'PLC-BASE');
    await page.getByRole('button', { name: /^PLC-BASE Standard PLC/ }).click();
    await expectStep(page, 'attributes', 'suitabilityTab');
    await page.getByRole('tab', { name: 'Suitability' }).click();
    await next(page);
    await expectStep(page, 'attributes', 'fillProperties');
    await typeInto(field(page, 'Relay outputs'), '4');
    await typeInto(field(page, 'PowerFET outputs'), '6');
    await typeInto(field(page, 'Digital inputs'), '8');
    await typeInto(field(page, '4-20 mA analog inputs'), '2');
    await typeInto(field(page, 'RS-485 ports'), '2');
    await choose(page, /^I2C peripheral bus/, 'Yes');
    await typeInto(field(page, 'Licensed outputs tier'), '10');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'attributes', 'done');
    await next(page);
    await expect(page.getByText('Chapter Custom product properties complete', { exact: true })).toBeVisible();

    // Verify saved attribute definitions and controller properties via API.
    const defsRes = await request.get(`${api}/attribute-definitions`, {
      headers,
      params: { scope: 'product' },
    });
    await expect(defsRes).toBeOK();
    expect(await defsRes.json()).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ key: 'relay_count', kind: 'number', scope: 'product' }),
        expect.objectContaining({ key: 'fet_count', kind: 'number', scope: 'product' }),
        expect.objectContaining({ key: 'digital_inputs', kind: 'number', scope: 'product' }),
        expect.objectContaining({ key: 'analog_4_20ma_inputs', kind: 'number', scope: 'product' }),
        expect.objectContaining({ key: 'rs485_ports', kind: 'number', scope: 'product' }),
        expect.objectContaining({ key: 'i2c_bus', kind: 'boolean', scope: 'product' }),
        expect.objectContaining({ key: 'licensed_outputs_tier', kind: 'number', scope: 'product' }),
      ]),
    );

    const prodRes = await request.get(`${api}/products`, { headers, params: { q: 'PLC-BASE' } });
    await expect(prodRes).toBeOK();
    const ctrl = (await prodRes.json()).items.find((i: { code: string }) => i.code === 'PLC-BASE');
    expect(ctrl).toBeTruthy();

    const attrsRes = await request.get(`${api}/products/${ctrl.id}/attributes`, { headers });
    await expect(attrsRes).toBeOK();
    expect(await attrsRes.json()).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ key: 'relay_count', kind: 'number', value: '4' }),
        expect.objectContaining({ key: 'fet_count', kind: 'number', value: '6' }),
        expect.objectContaining({ key: 'digital_inputs', kind: 'number', value: '8' }),
        expect.objectContaining({ key: 'analog_4_20ma_inputs', kind: 'number', value: '2' }),
        expect.objectContaining({ key: 'rs485_ports', kind: 'number', value: '2' }),
        expect.objectContaining({ key: 'i2c_bus', kind: 'boolean', value: 'true' }),
        expect.objectContaining({ key: 'licensed_outputs_tier', kind: 'number', value: '10' }),
      ]),
    );
    await startNextChapter(page);
  });
  await saveBrowser(page, 14);
});

test('the tutorial from chapter 15: from delivering to a credit note', async ({ browser, request }) => {
  const page = await goOnAfter(browser, 14);

  await test.step('chapter 15: delivering and invoicing', async () => {
    // The order of chapter 12 is found, so `needs` is skipped automatically.
    await expectStep(page, 'delivering', 'openOrder');
    await takeMeThere(page);
    await expectStep(page, 'delivering', 'reserve');
    await page.getByRole('button', { name: 'Reserve', exact: true }).click();
    await expectStep(page, 'delivering', 'plan');
    await page.getByRole('button', { name: 'New delivery' }).click();
    await expectStep(page, 'delivering', 'ship');
    await page.getByRole('button', { name: 'Ship', exact: true }).click();
    await expectStep(page, 'delivering', 'turnover');
    await takeMeThere(page);
    await page.getByRole('button', { name: 'Edit', exact: true }).click();
    await choose(page, /^Counts toward rebate turnover/, 'Yes');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'delivering', 'draft');
    await railTo(page, 'Finance');
    await segment(page, 'Customer invoices');
    await page.getByRole('button', { name: 'New customer invoice' }).click();
    await searchPick(page, 'Shipped delivery', 'Brightwheel', /Brightwheel/);
    await page.getByRole('button', { name: 'Save draft' }).click();
    await expectStep(page, 'delivering', 'post');
    await page.getByRole('button', { name: /Brightwheel/ }).first().click();
    await page.getByRole('button', { name: 'Post document' }).click();
    await expectStep(page, 'delivering', 'done');
    expect(await storyInvoice(request)).toMatchObject({ status: 'posted', gross_total: '14500.00' });
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 16: starting the books', async () => {
    await expectStep(page, 'books', 'open');
    await railTo(page, 'Accounting');
    await expectStep(page, 'books', 'setup');
    await segment(page, 'Posting');
    await page.getByRole('button', { name: 'Set up accounting' }).click();
    await expectStep(page, 'books', 'automatic');
    await page.getByRole('switch', { name: /^Automatic posting/ }).click();
    await expectStep(page, 'books', 'earlier');
    await page.getByRole('button', { name: 'Post them', exact: true }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Post them', exact: true }).click();
    await expectStep(page, 'books', 'entry');
    await segment(page, 'Entries');
    await page.getByRole('button', { name: /SAL/ }).first().click();
    await expectStep(page, 'books', 'read');
    await next(page);
    await expectStep(page, 'books', 'done');
    const entries = await request.get(`${api}/accounting/entries`, { headers });
    await expect(entries).toBeOK();
    const sources = (await entries.json()).items.map((e: { source_type: string }) => e.source_type);
    expect(sources).toEqual(expect.arrayContaining(['customer_invoice', 'supplier_invoice']));
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 17: getting paid', async () => {
    await expectStep(page, 'bank', 'account');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Bank');
    await page.getByRole('button', { name: 'Bank accounts' }).click();
    await page.getByRole('button', { name: 'New bank account' }).click();
    await typeInto(field(page, 'IBAN'), 'BE68 5390 0754 7034');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'bank', 'statement');
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    await page.getByRole('button', { name: 'Simulate bank statement' }).click();
    await expectStep(page, 'bank', 'confirm');
    await page.getByRole('button', { name: /BE68539007547034/ }).first().click();
    await page.getByRole('button', { name: 'Confirm 1 certain' }).click();
    await expectStep(page, 'bank', 'paid');
    expect(await storyInvoice(request)).toMatchObject({ payment_state: 'paid' });
    await next(page);
    await expectStep(page, 'bank', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 18: paying suppliers', async () => {
    // The approved invoice of the supplier is in the books, so `needs` is skipped automatically.
    await expectStep(page, 'paying', 'account');
    await railTo(page, 'Finance');
    await overviewTab(page);
    await segment(page, 'Supplier bank accounts');
    await page.getByRole('button', { name: 'Add a bank account' }).click();
    await searchPick(page, 'Supplier', 'Voltaic', /Voltaic Drives/);
    await typeInto(field(page, 'IBAN'), 'DE89 3704 0044 0532 0130 00');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'paying', 'alone');
    await segment(page, 'Settings');
    await page.getByRole('switch', { name: /^One person may pay alone/ }).click();
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'paying', 'check');
    await segment(page, 'Supplier bank accounts');
    await page.getByRole('button', { name: 'Confirm', exact: true }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Confirm', exact: true }).click();
    await expectStep(page, 'paying', 'prepare');
    await segment(page, 'Payment runs');
    await page.getByRole('button', { name: 'New payment run' }).click();
    await page.getByRole('button', { name: /^Invoices due by/ }).click();
    // The invoice is due in 30 days: two months ahead is late enough in any month.
    await pickLaterMonth(page, 2);
    await page.getByRole('button', { name: 'OK', exact: true }).click();
    await page.getByRole('button', { name: 'Prepare', exact: true }).click();
    await expectStep(page, 'paying', 'approve');
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'paying', 'file');
    // Outside a live environment no file is made for the bank, and the run stays approved.
    await page.getByRole('button', { name: 'Make the file' }).click();
    await expect(page.getByText(/only in a live environment/).first()).toBeVisible();
    await next(page);
    await expectStep(page, 'paying', 'state');
    await segment(page, 'Supplier invoices');
    const invoices = await request.get(`${api}/supplier-invoices`, { headers, params: { q: 'TUT-INV-001' } });
    await expect(invoices).toBeOK();
    expect((await invoices.json()).items[0]).toMatchObject({ payment_state: 'in_payment', amount_due: '7078.50' });
    await next(page);
    await expectStep(page, 'paying', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 19: reading the figures', async () => {
    await expectStep(page, 'figures', 'profit');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Financial reports');
    await expectStep(page, 'figures', 'margin');
    await next(page);
    await expectStep(page, 'figures', 'behind');
    await page.getByRole('cell', { name: /^5000/ }).first().click();
    await expectStep(page, 'figures', 'balance');
    // The arrow of the ledger; the narrator card has a Back button as well.
    await page.getByRole('button', { name: 'Back', exact: true }).first().click();
    await reportChip(page, 'Balance sheet');
    await expectStep(page, 'figures', 'sides');
    await next(page);
    await expectStep(page, 'figures', 'cash');
    await reportChip(page, 'Cash flow');
    await expectStep(page, 'figures', 'moved');
    await next(page);
    await expectStep(page, 'figures', 'aged');
    await segment(page, 'Aged balances');
    await segment(page, 'Suppliers');
    await expectStep(page, 'figures', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 20: barcodes and counting', async () => {
    const barcode = '2000000000015';
    await expectStep(page, 'scanning', 'barcode');
    await takeMeThere(page);
    await page.getByRole('button', { name: 'Edit', exact: true }).click();
    await typeInto(field(page, 'Add a barcode'), barcode);
    await page.keyboard.press('Enter');
    await seen(page, barcode);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'scanning', 'count');
    await railTo(page, 'Stock');
    await page.getByRole('button', { name: 'Stock counts', exact: true }).click();
    await page.getByRole('button', { name: 'New count', exact: true }).click();
    await choose(page, /^Warehouse/, /^MAIN/);
    await searchPick(page, 'Only one product (optional)', 'CONV-BELT-1M', /^CONV-BELT-1M/);
    await page.getByRole('button', { name: 'Start count', exact: true }).click();
    await expectStep(page, 'scanning', 'scan');
    // Five were built for stock, and one is missing.
    for (let i = 1; i <= 4; i++) {
      await scan(page, 'Scan', barcode);
      // Expected, and the difference.
      await seen(page, `5 pcs\n${i - 5}`);
    }
    await page.getByRole('button', { name: 'Post count', exact: true }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Post count', exact: true }).click();
    await expectStep(page, 'scanning', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 21: picking, packing and shipping', async () => {
    await expectStep(page, 'picking', 'orders');
    await page.getByRole('button', { name: 'Prepare two orders' }).click();
    // The button makes a warehouse, products, stock and two orders, one call after the other: that
    // alone takes most of the usual 20 seconds.
    await expectStep(page, 'picking', 'plan', 60_000);
    await railTo(page, 'Deliveries');
    await page.getByRole('button', { name: 'Pick lists', exact: true }).click();
    await page.getByRole('button', { name: 'Plan picking', exact: true }).click();
    await typeInto(field(page, 'Carrier'), 'Demo Express');
    await page.keyboard.press('Enter');
    const candidates = await (await request.get(`${api}/pick-lists/candidates`, { headers })).json();
    expect(candidates).toHaveLength(2);
    for (const c of candidates) {
      expect(c).toMatchObject({ carrier: 'Demo Express', warehouses: ['TUT'] });
      await page.getByRole('checkbox', { name: `Select ${c.delivery_note_number}` }).click();
    }
    await page.getByRole('button', { name: 'Make pick lists (2)', exact: true }).click();
    const made = page.waitForResponse((r) => r.request().method() === 'POST' && r.url().endsWith('/pick-lists'));
    await page.getByRole('button', { name: 'Make pick lists', exact: true }).last().click();
    const [list] = await (await made).json();
    await expectStep(page, 'picking', 'open');
    await page.getByRole('button', { name: list.number }).click();
    await expectStep(page, 'picking', 'place');
    await scan(page, 'Scan location TUT/A-01', 'TUT-A-01');
    await expectStep(page, 'picking', 'goods');
    await scan(page, 'Scan TUT-ROLLER', 'TUT-ROLLER');
    await seen(page, '1 of 2 pcs scanned');
    await scan(page, 'Scan TUT-ROLLER', 'TUT-ROLLER');
    await expectStep(page, 'picking', 'button');
    await page.getByRole('button', { name: '4 pcs picked', exact: true }).click();
    await expectStep(page, 'picking', 'short');
    await page.getByRole('button', { name: 'Less found', exact: true }).click();
    await typeInto(field(page, 'How much did you pick?'), '2');
    await page.getByRole('button', { name: 'Confirm', exact: true }).click();
    await expectStep(page, 'picking', 'pack');
    await dump(page, 'picking-done');
    const order = async (ref: string) =>
      (await (await request.get(`${api}/orders`, { headers, params: { q: ref } })).json()).items[0];
    const note = async (ref: string) =>
      (await (await request.get(`${api}/orders/${(await order(ref)).id}/deliveries`, { headers })).json())[0];
    await page.getByRole('button', { name: `Pack ${(await note('TUT-PICK-1')).number}` }).click();
    await scan(page, 'Scan into package 1', 'TUT-ROLLER');
    await seen(page, '1 of 2 pcs packed');
    await scan(page, 'Scan into package 1', 'TUT-ROLLER');
    await expectStep(page, 'picking', 'weight');
    await page.getByRole('button', { name: 'Edit', exact: true }).click();
    await typeInto(field(page, 'Weight (kg)'), '3.5');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'picking', 'papers');
    await dump(page, 'picking-packed');
    await next(page);
    await expectStep(page, 'picking', 'ship');
    await page.getByRole('button', { name: 'Ship', exact: true }).click();
    await typeInto(field(page, 'Tracking number'), 'DEMO-0001');
    await page.getByRole('button', { name: 'Ship', exact: true }).last().click();
    await expectStep(page, 'picking', 'second');
    await takeMeThere(page);
    await seen(page, '0 of 4 pcs packed');
    await scan(page, 'Scan into package 1', 'TUT-BELT');
    await seen(page, '1 of 2 pcs packed');
    for (const done of ['4 of 4 pcs packed', '2 of 2 pcs packed']) {
      await page.getByRole('button', { name: 'Rest in package 1', exact: true }).first().click();
      await seen(page, done);
    }
    await page.getByRole('button', { name: 'Ship', exact: true }).click();
    await page.getByRole('button', { name: 'Ship', exact: true }).last().click();
    await expectStep(page, 'picking', 'rest');
    await takeMeThere(page);
    await expect(page.getByRole('button', { name: 'New delivery' })).toBeVisible();
    await dump(page, 'picking-rest');
    expect(await order('TUT-PICK-1')).toMatchObject({ status: 'shipped' });
    expect(await order('TUT-PICK-2')).toMatchObject({ status: 'partially_shipped' });
    expect(await note('TUT-PICK-1')).toMatchObject({ status: 'shipped', tracking_number: 'DEMO-0001', carrier: 'Demo Express' });
    await next(page);
    await expectStep(page, 'picking', 'done');
    await next(page);
    await expect(page.getByText('Chapter Picking, packing and shipping complete', { exact: true }).first()).toBeVisible();
    await startNextChapter(page);
  });

  await test.step('chapter 22: the calendar', async () => {
    await expectStep(page, 'calendar', 'open');
    await railTo(page, 'Calendar');
    await expectStep(page, 'calendar', 'room');
    await page.getByRole('button', { name: 'Calendar settings', exact: true }).click();
    await typeInto(field(page, 'Name'), 'Meeting room');
    await typeInto(field(page, 'Seats'), '8');
    await page.getByRole('button', { name: 'Add', exact: true }).click();
    await expectStep(page, 'calendar', 'plan');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    // The way to the ticket closes a window that is still open.
    await expect(page.getByRole('button', { name: 'Save', exact: true })).toHaveCount(0);
    await takeMeThere(page);
    await page.getByRole('button', { name: 'Plan meeting', exact: true }).click();
    await typeInto(field(page, 'Title'), 'Installation at Brightwheel');
    await page.getByRole('checkbox', { name: 'Add colleague', exact: true }).click();
    await page.getByRole('checkbox', { name: 'Dina Dispatcher' }).click();
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await page.getByRole('checkbox', { name: 'Meeting room' }).click();
    await findTime(page, 0);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'calendar', 'look');
    await takeMeThere(page);
    const planned = (await (await request.get(`${api}/calendar/events`, { headers })).json())[0];
    expect(planned).toMatchObject({ record_kind: 'ticket', resources: [{ name: 'Meeting room' }] });
    await openMeeting(page, planned.starts_at);
    await seen(page, 'Dina Dispatcher');
    await next(page);
    await expectStep(page, 'calendar', 'move');
    await page.getByRole('button', { name: 'Change', exact: true }).click();
    await findTime(page, 1);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'calendar', 'people');
    const moved = (await (await request.get(`${api}/calendar/events`, { headers })).json())[0];
    expect(moved.starts_at).not.toBe(planned.starts_at);
    await page.getByRole('button', { name: 'Only me', exact: true }).click();
    await page.getByRole('checkbox', { name: 'Dina Dispatcher' }).click();
    await page.getByRole('button', { name: 'Show', exact: true }).click();
    await seen(page, '2 people');
    await cardNext(page);
    await expectStep(page, 'calendar', 'done');
    await cardNext(page);
    await startNextChapter(page);
  });

  await test.step('chapter 23: buying at the right price', async () => {
    await expectStep(page, 'offers', 'product');
    await takeMeThere(page);
    await page.getByRole('button', { name: 'Add product', exact: true }).click();
    await searchPick(page, 'Product', 'VFD-3P-055', /^VFD-3P-055/);
    await typeInto(field(page, 'Lead time (days)'), '5');
    await typeInto(field(page, 'Min. order qty'), '1');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'offers', 'breaks');
    // Each row has this button, and the new row may still be on its way.
    const drive = page.getByRole('group', { name: /^VFD-3P-055/ });
    await drive.getByRole('button', { name: 'Prices by date', exact: true }).click();
    await newPrices(page, 0, ['46', '41']);
    await expectStep(page, 'offers', 'later');
    await newPrices(page, 1, ['48', '43']);
    await expectStep(page, 'offers', 'order');
    await page.getByRole('button', { name: 'Close', exact: true }).last().click();
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await segment(page, 'Purchase orders');
    await page.getByRole('button', { name: 'New purchase order', exact: true }).click();
    await searchPick(page, 'Supplier', 'Ironbridge', /Ironbridge/);
    await typeInto(field(page, 'Quantity').last(), '25');
    // 25 at 41, the price from 25 pieces; the price of the minimum quantity would make 1150.
    await seen(page, '1.025');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'offers', 'read');
    const orders = await request.get(`${api}/purchase-orders`, { headers });
    await expect(orders).toBeOK();
    expect(await orders.json()).toContainEqual(expect.objectContaining({ supplier_name: 'Ironbridge Frames', subtotal: '1025.00' }));
    await next(page);
    await expectStep(page, 'offers', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 24: a machine of your own', async () => {
    const dialog = page.getByRole('alertdialog');
    await expectStep(page, 'assets', 'category');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Fixed assets');
    await page.getByRole('button', { name: 'Asset categories', exact: true }).click();
    await page.getByRole('button', { name: 'New category', exact: true }).click();
    await typeInto(field(page, 'Name'), 'Machines');
    await pickAccount(page, 'Asset account', '1500');
    await pickAccount(page, 'Account of what was depreciated', '1510');
    await pickAccount(page, 'Expense account', '6100');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'assets', 'invoice');
    await page.getByRole('button', { name: 'Close', exact: true }).last().click();
    await railTo(page, 'Finance');
    await overviewTab(page);
    await segment(page, 'Supplier invoices');
    await page.getByRole('button', { name: 'New supplier invoice', exact: true }).click();
    await searchPick(page, 'Supplier', 'TUT-SUP-B', /Ironbridge/);
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-003');
    await typeInto(field(page, 'Description'), 'Assembly machine');
    await typeInto(field(page, 'Quantity'), '1');
    await typeInto(field(page, 'Unit price'), '12000');
    await choose(page, 'Follows the product', 'Investment goods');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'assets', 'approve');
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await typeInto(dialog.getByRole('textbox').first(), 'machine agreed with Ironbridge');
    await dialog.getByRole('button', { name: 'Approve despite mismatch', exact: true }).click();
    await expectStep(page, 'assets', 'create');
    await page.getByRole('button', { name: 'Create asset', exact: true }).click();
    await choose(page, /^Category/, 'Machines');
    await dialog.getByRole('button', { name: 'Create asset', exact: true }).click();
    // Making the asset opens it.
    await expectStep(page, 'assets', 'activate');
    await page.getByRole('button', { name: 'Activate', exact: true }).click();
    await dialog.getByRole('button', { name: 'Activate', exact: true }).click();
    await expectStep(page, 'assets', 'plan');
    await seen(page, '11.800');
    await next(page);
    await expectStep(page, 'assets', 'month');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Fixed assets');
    await page.getByRole('button', { name: 'Depreciation', exact: true }).click();
    // The month that is over has nothing for a machine that is new.
    await seen(page, 'Nothing is due.');
    await page.getByRole('button', { name: /^Through/ }).click();
    await pickLaterMonth(page, 1, -new Date().getUTCDate());
    await page.getByRole('button', { name: 'OK', exact: true }).click();
    await page.getByRole('button', { name: 'Post', exact: true }).click();
    await expectStep(page, 'assets', 'profit');
    await page.getByRole('button', { name: 'Close', exact: true }).last().click();
    await segment(page, 'Financial reports');
    await expectStep(page, 'assets', 'read');
    await seen(page, '6100');
    const assets = await request.get(`${api}/accounting/assets`, { headers });
    await expect(assets).toBeOK();
    expect((await assets.json()).items).toMatchObject([
      { name: 'Assembly machine', status: 'active', value: '12000.00', book_value: '11800.00' },
    ]);
    await next(page);
    await expectStep(page, 'assets', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 25: a plan for the money', async () => {
    const dialog = page.getByRole('alertdialog');
    const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
    const line = async (code: string, amount: string, centre = false) => {
      await press('Add a line');
      await pickAccount(page, 'Account', code);
      if (centre) await choose(page, /^Cost centre/, 'WORK Workshop');
      await typeInto(field(page, 'Amount of the year'), amount);
      await press('Save');
    };
    await expectStep(page, 'budgets', 'centre');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Cost centres');
    await press('New cost centre or project');
    await choose(page, /^Type/, 'Cost centre');
    await typeInto(field(page, 'Code'), 'WORK');
    await typeInto(field(page, 'Name'), 'Workshop');
    await press('Save');
    await expectStep(page, 'budgets', 'budget');
    await segment(page, 'Budgets');
    await press('New budget');
    await typeInto(field(page, 'Name'), 'Plan');
    await press('Save');
    await expectStep(page, 'budgets', 'year');
    await line('6100', '2400');
    await expectStep(page, 'budgets', 'workshop');
    await line('6000', '500', true);
    await expectStep(page, 'budgets', 'approve');
    await press('Approve');
    await dialog.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'budgets', 'compare');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Financial reports');
    await reportChip(page, 'Budget against actual');
    await expectStep(page, 'budgets', 'read');
    await seen(page, '-2.200');
    await next(page);
    await expectStep(page, 'budgets', 'order');
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await segment(page, 'Purchase orders');
    await press('New purchase order');
    await searchPick(page, 'Supplier', 'Ironbridge', /Ironbridge/);
    await choose(page, /^Cost centre/, 'WORK Workshop');
    await typeInto(field(page, 'Quantity').last(), '15');
    await seen(page, '690');
    await press('Save');
    await expectStep(page, 'budgets', 'warning');
    await seen(page, 'over its budget');
    await next(page);
    await expectStep(page, 'budgets', 'copy');
    await takeMeThere(page);
    await press('Copy');
    await typeInto(field(page, 'Name'), 'Plan 2');
    await press('Save');
    await expectStep(page, 'budgets', 'raise');
    await page.getByRole('cell', { name: 'Workshop' }).last().click();
    await segment(page, 'Per year');
    await typeInto(field(page, 'Amount of the year'), '1000');
    await press('Save');
    await expectStep(page, 'budgets', 'again');
    await press('Approve');
    await dialog.getByRole('button', { name: 'Approve', exact: true }).click();
    await expectStep(page, 'budgets', 'buy');
    await takeMeThere(page);
    // It fits now, so nothing is asked.
    await press('Approve');
    await expectStep(page, 'budgets', 'done');
    const plans = await request.get(`${api}/accounting/budgets`, { headers });
    await expect(plans).toBeOK();
    expect(await plans.json()).toMatchObject([
      { name: 'Plan', status: 'approved', expense: '2900.00' },
      { name: 'Plan 2', status: 'approved', expense: '3400.00' },
    ]);
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 26: what do we need?', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    await expectStep(page, 'planning', 'order');
    await button('Take the big order').click();
    await expectStep(page, 'planning', 'run');
    await railTo(page, 'Production');
    await overviewTab(page);
    await button('Planning proposals').click();
    await button('Run planning').click();
    await expectStep(page, 'planning', 'read');
    const open = await request.get(`${api}/mrp/proposals`, { headers });
    await expect(open).toBeOK();
    expect(await open.json()).toMatchObject([
      { kind: 'production', product_code: 'CONV-BELT-1M', quantity: '24.0000' },
      { kind: 'purchase', product_code: 'MOT-3P-055', quantity: '13.0000' },
      { kind: 'reschedule_in', product_code: 'VFD-3P-055', quantity: '15.0000' },
    ]);
    await next(page);
    await expectStep(page, 'planning', 'build');
    await button('Create order').first().click();
    await expectStep(page, 'planning', 'buy');
    // The list is read again after each order; the motors are the only ones left to create.
    await expect(button('Create order')).toHaveCount(1);
    await button('Create order').click();
    await choose(page, /no preferred supplier/, 'Voltaic Drives Ltd');
    await button('Create order').last().click();
    await expectStep(page, 'planning', 'approve');
    await takeMeThere(page);
    await button('Approve').last().click();
    await expectStep(page, 'planning', 'sooner');
    await takeMeThere(page);
    await button('Reschedule').click();
    await expectStep(page, 'planning', 'again');
    await button('Run planning').click();
    await expectStep(page, 'planning', 'done');
    await seen(page, 'Nothing to buy or build.');
    const orders = await request.get(`${api}/purchase-orders`, { headers });
    await expect(orders).toBeOK();
    expect((await orders.json())[0]).toMatchObject({ supplier_name: 'Voltaic Drives Ltd', status: 'approved' });
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 27: a conveyor comes back', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const tab = (name: string) => page.getByRole('tab', { name, exact: true }).click();
    await expectStep(page, 'repairs', 'announce');
    await button('Announce the repair').click();
    await expectStep(page, 'repairs', 'register');
    await railTo(page, 'Receiving');
    await overviewTab(page);
    await searchPick(page, 'Customer (optional)', 'Brightwheel', /Brightwheel/);
    await page.getByRole('checkbox', { name: 'PostNL', exact: true }).click();
    await button('Register parcel').click();
    await expectStep(page, 'repairs', 'open');
    await railTo(page, 'Repair intake');
    await button('Open parcel').click();
    await button('Open parcel').last().click();
    await expectStep(page, 'repairs', 'match');
    await tab('To process');
    await button('Match with a repair').click();
    await seen(page, 'Score');
    await button('Match with a repair').last().click();
    await button('Confirm and link').click();
    await expectStep(page, 'repairs', 'route');
    await tab('To route');
    await button('Route to department').click();
    await choose(page, /^Department/, 'Mechanical workshop');
    await button('Route to department').last().click();
    await expectStep(page, 'repairs', 'start');
    await takeMeThere(page);
    await button('Start work').click();
    await expectStep(page, 'repairs', 'findings');
    await typeInto(field(page, 'What was found'), 'The belt is worn.');
    await typeInto(field(page, 'Diagnosis'), 'New belt fitted, runs well.');
    await button('Save findings').click();
    await expectStep(page, 'repairs', 'ready');
    await button('Mark as completed').click();
    await button('OK').click();
    await expectStep(page, 'repairs', 'ship');
    await button('Mark as shipped back').click();
    await expectStep(page, 'repairs', 'done');
    const repairs = await request.get(`${api}/repairs`, { headers });
    await expect(repairs).toBeOK();
    expect((await repairs.json()).items).toMatchObject([
      { status: 'shipped', customer_reference: 'TUT-REPAIR', findings: 'The belt is worn.' },
    ]);
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 28: Tom goes to Brightwheel', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    await expectStep(page, 'service', 'plan');
    await railTo(page, 'Jobs');
    await overviewTab(page);
    await button('New job').click();
    await typeInto(field(page, 'Title'), 'Put the conveyor back');
    await searchPick(page, 'Customer', 'Brightwheel', /Brightwheel/);
    await page.getByRole('checkbox', { name: 'Tom Technician' }).click();
    await typeInto(field(page, 'Tasks'), 'Put the conveyor in place\nTest it');
    await button('Save').click();
    await expectStep(page, 'service', 'start');
    await button('Start job').click();
    await expectStep(page, 'service', 'tasks');
    await page.getByRole('checkbox', { name: 'Put the conveyor in place' }).click();
    await page.getByRole('checkbox', { name: 'Test it' }).click();
    await expectStep(page, 'service', 'time');
    await button('Log work').click();
    await button('Save').click();
    await expectStep(page, 'service', 'part');
    await button('Add part').click();
    await typeInto(field(page, 'Description'), 'Floor bolts');
    await typeInto(field(page, 'Quantity'), '4');
    await button('Save').click();
    await expectStep(page, 'service', 'sign');
    await button('Capture signature').click();
    await typeInto(field(page, 'Name of the signer'), 'Maya Okafor');
    await drawSignature(page);
    await button('Save').click();
    await expectStep(page, 'service', 'complete');
    await button('Complete job').click();
    await typeInto(field(page, 'What was done (and anything left open)'), 'Conveyor in place, runs well.');
    await button('Complete job').last().click();
    await expectStep(page, 'service', 'report');
    const report = page.waitForResponse((r) => /\/field\/jobs\/[^/]+\/report$/.test(r.url()));
    await button('View report (PDF)').click();
    expect((await report).ok()).toBe(true);
    await next(page);
    await expectStep(page, 'service', 'done');
    const jobs = await request.get(`${api}/field/jobs`, { headers });
    await expect(jobs).toBeOK();
    expect(await jobs.json()).toMatchObject([
      { status: 'completed', tasks_done: 2, tasks_total: 2, technicians: [{ display_name: 'Tom Technician' }] },
    ]);
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 29: saying sorry with a credit note', async () => {
    const button = (name: string | RegExp) => page.getByRole('button', { name, exact: true });
    await expectStep(page, 'credit', 'open');
    await railTo(page, 'Finance');
    await overviewTab(page);
    await segment(page, 'Customer invoices');
    await button(/^INV-.*Brightwheel/).click();
    await expectStep(page, 'credit', 'draft');
    await button('New credit note').click();
    await typeInto(field(page, 'Credit reason'), 'One day without the conveyor');
    await typeInto(field(page, /\(pcs\)$/), '1');
    // With the focus and no text yet, its name also has the amount it suggests.
    await typeInto(field(page, /^Excluding VAT/), '200');
    await button('Save draft').click();
    await expectStep(page, 'credit', 'post');
    await button('Close').click();
    await button(/^Draft · Brightwheel/).click();
    await button('Post document').click();
    await expectStep(page, 'credit', 'owed');
    await button('Close').click();
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Aged balances');
    await expectStep(page, 'credit', 'settle');
    await seen(page, '-200');
    const notes = await request.get(`${api}/customer-invoices?kind=credit_note`, { headers });
    await expect(notes).toBeOK();
    expect(await notes.json()).toMatchObject([
      { status: 'posted', gross_total: '200.00', reason: 'One day without the conveyor', payment_state: 'not_paid' },
    ]);
    await next(page);
    await expectStep(page, 'credit', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await saveBrowser(page, 29);
  await page.context().close();
});

test('the tutorial from chapter 30: from the VAT return to buying again', async ({ browser, request }) => {
  const page = await goOnAfter(browser, 29);

  await test.step('chapter 30: the VAT return', async () => {
    // The company is in Belgium and has posted invoices, so `needs` is skipped automatically.
    await expectStep(page, 'vat', 'open');
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Financial reports');
    await reportChip(page, 'VAT return (Belgium)');
    await expectStep(page, 'vat', 'month');
    await seen(page, 'one calendar month or one calendar quarter');
    const vatReturn = async (query = '') => {
      const res = await request.get(`${api}/accounting/reports/belgian-vat-return${query}`, { headers });
      await expect(res).toBeOK();
      return res.json();
    };
    // The month of the invoice, as the learner reads it in the drop-down.
    const month = Number((await storyInvoice(request)).document_date.slice(5, 7));
    await choose(page, /^From period/, new RegExp(`^${month} \\(`));
    await choose(page, /^To period/, new RegExp(`^${month} \\(`));
    await expectStep(page, 'vat', 'sales');
    const { grids, problems } = await vatReturn(`?from_period=${month}&to_period=${month}`);
    expect(problems).toEqual([]);
    expect(Object.fromEntries(grids.map((g: { grid: string; amount: string }) => [g.grid, Number(g.amount)]))).toMatchObject({
      45: 14500, 49: 200, 83: 12000, 59: 3748.5, 72: 3748.5,
    });
    await next(page);
    await expectStep(page, 'vat', 'behind');
    await page.getByRole('cell', { name: '59', exact: true }).click();
    await expectStep(page, 'vat', 'result');
    await seen(page, 'TUT-INV-003');
    await page.getByRole('button', { name: 'Close', exact: true }).last().click();
    await next(page);
    await expectStep(page, 'vat', 'clients');
    await reportChip(page, 'Client listing (Belgium)');
    // It opens on last year, the one that is normally filed.
    await choose(page, /^Calendar year/, (await storyInvoice(request)).document_date.slice(0, 4));
    await expectStep(page, 'vat', 'listing');
    await seen(page, 'BE0123456749');
    await next(page);
    await expectStep(page, 'vat', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 31: closing the year', async () => {
    // The books have the invoice of the story, so `needs` is skipped automatically.
    await expectStep(page, 'yearEnd', 'open');
    await segment(page, 'Fiscal years');
    await expectStep(page, 'yearEnd', 'next');
    await page.getByRole('button', { name: 'New fiscal year', exact: true }).click();
    await page.getByRole('button', { name: 'OK', exact: true }).click();
    await expectStep(page, 'yearEnd', 'official');
    await page.getByRole('switch', { name: /TradoCraft is our official ledger/ }).click();
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'yearEnd', 'close');
    const year = (await storyInvoice(request)).document_date.slice(0, 4);
    await page.getByRole('button', { name: new RegExp(`^${year} · Open`) }).click();
    await page.getByRole('button', { name: 'Close the year', exact: true }).click();
    await expectStep(page, 'yearEnd', 'result');
    await seen(page, 'Retained earnings');
    const yearsRes = await request.get(`${api}/accounting/fiscal-years`, { headers });
    await expect(yearsRes).toBeOK();
    const years: { id: string; name: string }[] = await yearsRes.json();
    expect(years.map((y) => y.name)).toEqual([String(Number(year) + 1), year]);
    const previewRes = await request.get(`${api}/accounting/fiscal-years/${years[1].id}/close-preview`, { headers });
    await expect(previewRes).toBeOK();
    const preview = await previewRes.json();
    expect(Number(preview.income)).toBe(14300);
    expect(Number(preview.result)).toBeGreaterThan(12000);
    // Nothing else stands in the way, so the year can be closed after its last day.
    expect(preview.problems.map((p: { code: string }) => p.code)).toEqual(['not_ended']);
    await page.getByRole('button', { name: 'Cancel', exact: true }).last().click();
    await next(page);
    await expectStep(page, 'yearEnd', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 32: what the goods really cost', async () => {
    const dialog = page.getByRole('alertdialog');
    // The goods of chapter 6 are there, so `needs` is skipped automatically.
    await expectStep(page, 'landed', 'invoice');
    await railTo(page, 'Finance');
    await overviewTab(page);
    await segment(page, 'Supplier invoices');
    await page.getByRole('button', { name: 'New supplier invoice', exact: true }).click();
    await searchPick(page, 'Supplier', 'TUT-SUP-A', /Voltaic/);
    await typeInto(field(page, 'Invoice number'), 'TUT-INV-004');
    await typeInto(field(page, 'Description'), 'Transport');
    await typeInto(field(page, 'Quantity'), '1');
    await typeInto(field(page, 'Unit price'), '180');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'landed', 'approve');
    await page.getByRole('button', { name: 'Approve', exact: true }).click();
    await typeInto(dialog.getByRole('textbox').first(), 'transport of our order');
    await dialog.getByRole('button', { name: 'Approve despite mismatch', exact: true }).click();
    await expectStep(page, 'landed', 'choose');
    await page.getByRole('button', { name: 'Spread over receipts', exact: true }).click();
    const receipts = dialog.getByRole('checkbox', { name: /^GR/ });
    // The list is still loading when the dialog opens.
    await expect(receipts).toHaveCount(2);
    for (const receipt of await receipts.all()) await receipt.click();
    await dialog.getByRole('checkbox', { name: 'Quantity', exact: true }).click();
    await dialog.getByRole('button', { name: 'Show the shares', exact: true }).click();
    await expectStep(page, 'landed', 'book');
    await dialog.getByRole('button', { name: 'Spread over receipts', exact: true }).click();
    await expectStep(page, 'landed', 'result');
    const res = await request.get(`${api}/supplier-invoices?q=TUT-INV-004`, { headers });
    await expect(res).toBeOK();
    const { items } = await res.json();
    const costsRes = await request.get(`${api}/supplier-invoices/${items[0].id}/landed-costs`, { headers });
    await expect(costsRes).toBeOK();
    const [cost] = await costsRes.json();
    // 180 euros over 90 pieces; what already left the stock is a price difference.
    expect(cost.lines.map((l: { amount: string; quantity: string }) => Number(l.amount) / Number(l.quantity))).toEqual([2, 2, 2, 2, 2, 2]);
    const sum = (key: string) => cost.lines.reduce((t: number, l: Record<string, string>) => t + Number(l[key]), 0);
    expect([sum('in_stock'), sum('price_difference')]).toEqual([120, 60]);
    await next(page);
    await expectStep(page, 'landed', 'value');
    await railTo(page, 'Stock');
    await page.getByRole('button', { name: 'Stock value', exact: true }).click();
    await expectStep(page, 'landed', 'motor');
    await page.getByRole('button', { name: /^MOT-3P-055/ }).click();
    await expectStep(page, 'landed', 'why');
    const valueRes = await request.get(`${api}/inventory/valuation`, { headers });
    await expect(valueRes).toBeOK();
    const motor = (await valueRes.json()).lines.find((l: { product_code: string }) => l.product_code === 'MOT-3P-055');
    expect(Number(motor.average_cost)).toBe(122);
    const changesRes = await request.get(`${api}/inventory/products/${motor.product_id}/cost`, { headers });
    await expect(changesRes).toBeOK();
    const [change] = (await changesRes.json()).items;
    expect([change.reason, change.document_number]).toEqual(['landed_cost', 'TUT-INV-004']);
    expect([Number(change.average_before), Number(change.average_after)]).toEqual([120, 122]);
    await next(page);
    await expectStep(page, 'landed', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 33: where do the goods go?', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const dialog = page.getByRole('alertdialog');
    // The planning of chapter 26 ordered the motors, so `needs` is skipped automatically.
    await expectStep(page, 'putAway', 'places');
    await railTo(page, 'Stock');
    await overviewTab(page);
    await button('Warehouses').click();
    for (const code of ['IN', 'M-01']) {
      // The first of the two warehouses is MAIN.
      await button('New location').first().click();
      await typeInto(field(page, 'Code'), code);
      await button('OK').click();
      await expect(dialog).toBeHidden();
    }
    await expectStep(page, 'putAway', 'receiving');
    await page.getByRole('button', { name: /^IN\b/ }).click();
    await choose(page, /^Type/, 'Receiving');
    await button('Save').click();
    await expectStep(page, 'putAway', 'rule');
    await railTo(page, 'Stock');
    await overviewTab(page);
    await button('Put away').click();
    await button('Put-away rules').click();
    await button('New rule').click();
    await choose(page, /^For/, /^Product$/);
    await searchPick(page, 'Product', 'MOT-3P-055', /MOT-3P-055/);
    await choose(page, /^To/, 'M-01');
    await button('Save').click();
    await expectStep(page, 'putAway', 'receive');
    await takeMeThere(page);
    await button('Receive goods').click();
    // The one receiving location is proposed, and so is everything that was ordered.
    await expect(dialog.getByRole('button', { name: /MAIN\/IN/ })).toBeVisible();
    await expect(field(page, 'Quantity to receive')).toHaveValue('13');
    await dialog.getByRole('button', { name: 'Receive goods' }).click();
    await expectStep(page, 'putAway', 'list');
    await railTo(page, 'Stock');
    await overviewTab(page);
    await button('Put away').click();
    await expectStep(page, 'putAway', 'goods');
    await seen(page, 'MAIN/IN → MAIN/M-01');
    await scan(page, 'Scan the goods', 'MOT-3P-055');
    await expectStep(page, 'putAway', 'rack');
    await scan(page, 'Scan location MAIN/M-01', 'MAIN-M-01');
    await expectStep(page, 'putAway', 'stock');
    await takeMeThere(page);
    const rows = await request.get(`${api}/inventory/stock`, { headers, params: { q: 'MOT-3P-055' } });
    await expect(rows).toBeOK();
    const motors = (await rows.json()).items as Array<{ location: string; on_hand: string }>;
    expect(Object.fromEntries(motors.map((m) => [m.location, Number(m.on_hand)]))).toEqual({
      'MAIN/MAIN': 15,
      'MAIN/M-01': 13,
    });
    await next(page);
    await expectStep(page, 'putAway', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 34: the shelf is almost empty', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const dialog = page.getByRole('alertdialog');
    const stock = async (name: string) => {
      await railTo(page, 'Stock');
      await overviewTab(page);
      await button(name).click();
    };
    // The motors of chapter 33 are in their rack, so `needs` is skipped automatically.
    await expectStep(page, 'replenish', 'shelf');
    await stock('Warehouses');
    await button('New location').first().click();
    await typeInto(field(page, 'Code'), 'P-01');
    await button('OK').click();
    await expect(dialog).toBeHidden();
    await expectStep(page, 'replenish', 'picking');
    await page.getByRole('button', { name: /^P-01\b/ }).click();
    await choose(page, /^Type/, 'Picking');
    await button('Save').click();
    await expectStep(page, 'replenish', 'level');
    await stock('Fill picking locations');
    await button('Minimum and maximum').click();
    await button('Add product').click();
    await searchPick(page, 'Product', 'MOT-3P-055', /MOT-3P-055/);
    await choose(page, /^Picking location/, 'P-01');
    await typeInto(field(page, 'Minimum'), '4');
    await typeInto(field(page, 'Maximum'), '10');
    await button('Save').click();
    await expectStep(page, 'replenish', 'list');
    await stock('Fill picking locations');
    await expectStep(page, 'replenish', 'goods');
    await seen(page, 'MAIN/M-01 → MAIN/P-01');
    await scan(page, 'Scan the goods', 'MOT-3P-055');
    await expectStep(page, 'replenish', 'fill');
    await scan(page, 'Scan location MAIN/P-01', 'MAIN-P-01');
    await expectStep(page, 'replenish', 'stock');
    await takeMeThere(page);
    const rows = await request.get(`${api}/inventory/stock`, { headers, params: { q: 'MOT-3P-055' } });
    await expect(rows).toBeOK();
    const motors = (await rows.json()).items as Array<{ location: string; on_hand: string }>;
    expect(Object.fromEntries(motors.map((m) => [m.location, Number(m.on_hand)]))).toEqual({
      'MAIN/MAIN': 15,
      'MAIN/M-01': 3,
      'MAIN/P-01': 10,
    });
    await next(page);
    await expectStep(page, 'replenish', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 35: on its way', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const dialog = page.getByRole('alertdialog');
    const motors = async () => {
      const rows = await request.get(`${api}/inventory/stock`, { headers, params: { q: 'MOT-3P-055' } });
      await expect(rows).toBeOK();
      const items = (await rows.json()).items as Array<{ location: string; on_hand: string }>;
      return Object.fromEntries(items.map((m) => [m.location, Number(m.on_hand)]));
    };
    // The motors and the spare parts warehouse are there, so `needs` is skipped automatically.
    await expectStep(page, 'transfer', 'create');
    await railTo(page, 'Stock');
    await overviewTab(page);
    await button('Transfers between warehouses').click();
    await button('New transfer').click();
    await choose(page, /^From/, /^MAIN · /);
    await choose(page, /^To/, /^TUT · /);
    await dialog.getByRole('button', { name: 'New transfer', exact: true }).click();
    await expectStep(page, 'transfer', 'goods');
    await button('Add goods').click();
    await searchPick(page, 'Product', 'MOT-3P-055', /MOT-3P-055/);
    await choose(page, /^Taken from/, /^MAIN\/MAIN · /);
    await typeInto(field(page, 'Quantity'), '6');
    await dialog.getByRole('button', { name: 'Add goods', exact: true }).click();
    await expectStep(page, 'transfer', 'send');
    await button('Send').click();
    await dialog.getByRole('button', { name: 'Send', exact: true }).click();
    await expectStep(page, 'transfer', 'underway');
    await takeMeThere(page);
    expect(await motors()).toEqual({ 'MAIN/MAIN': 9, 'MAIN/M-01': 3, 'MAIN/P-01': 10 });
    await next(page);
    await expectStep(page, 'transfer', 'part');
    await takeMeThere(page);
    await typeInto(field(page, /Quantity$/), '5');
    await choose(page, /^Received in/, /^MAIN · /);
    await button('Receive').click();
    await expectStep(page, 'transfer', 'rest');
    await button('Everything arrived').click();
    await button('Receive').click();
    await expectStep(page, 'transfer', 'stock');
    expect(await motors()).toEqual({ 'MAIN/MAIN': 9, 'MAIN/M-01': 3, 'MAIN/P-01': 10, 'TUT/MAIN': 6 });
    await next(page);
    await expectStep(page, 'transfer', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 36: count a little every day', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    // The motors are in MAIN, so `needs` is skipped automatically.
    await expectStep(page, 'cycle', 'plan');
    await railTo(page, 'Stock');
    await overviewTab(page);
    await button('Stock counts').click();
    await button('Planned counts').click();
    await button('Settings').click();
    await button('Save').click();
    await expectStep(page, 'cycle', 'classes');
    const all = await (await request.get(`${api}/inventory/warehouses`, { headers })).json();
    const id = all.find((w: { code: string }) => w.code === 'MAIN').id;
    const classes = await (await request.get(`${api}/inventory/count-plans/${id}/products`, { headers })).json();
    // As the text of this step says.
    expect(
      Object.fromEntries(classes.items.map((p: { product_code: string; class: string }) => [p.product_code, p.class])),
    ).toMatchObject({ 'MOT-3P-055': 'A', 'CONV-BELT-1M': 'A', 'VFD-3P-055': 'B', 'PLC-BASE': 'C' });
    await next(page);
    await expectStep(page, 'cycle', 'now');
    await button('Make a count now').click();
    await expectStep(page, 'cycle', 'first');
    /** Types the number at a product; its row, with what is expected, is the name of the field. */
    const count = async (code: string, quantity?: string) => {
      const line = field(page, new RegExp(`^${code} `));
      const expected = /(\d+) pcs$/.exec((await line.getAttribute('aria-label')) ?? '')?.[1];
      await typeInto(line, quantity ?? expected ?? '');
    };
    await count('MOT-3P-055', '2');
    await count('PLC-BASE');
    await count('VFD-3P-055');
    await button('Check').click();
    await expectStep(page, 'cycle', 'second');
    await typeInto(field(page, /^MOT-3P-055 /), '3');
    await button('Post count').click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Post count', exact: true }).click();
    await expectStep(page, 'cycle', 'accuracy');
    await takeMeThere(page);
    // One conveyor was missing in chapter 20; the motors are right, because of the second count.
    await seen(page, '75% right');
    await seen(page, '3 of 4 lines · 1 counted twice');
    await next(page);
    await expectStep(page, 'cycle', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 37: call back a bad lot', async () => {
    const button = (name: string | RegExp) => page.getByRole('button', { name, exact: true });
    const dialog = page.getByRole('alertdialog');
    await expectStep(page, 'recall', 'goods');
    await button('Prepare the sensors').click();
    // Two orders from quotation to delivery take a while on a busy machine.
    await expectStep(page, 'recall', 'open', 60_000);
    await railTo(page, 'Stock');
    await overviewTab(page);
    await button('Lots').click();
    await page.getByRole('button', { name: /LS-2024-07/ }).first().click();
    await expectStep(page, 'recall', 'block');
    await button('Block').click();
    await typeInto(field(page, 'Reason'), 'Fails when warm');
    await dialog.getByRole('button', { name: 'Block', exact: true }).click();
    await expectStep(page, 'recall', 'trace');
    await button('Trace').click();
    await seen(page, 'Brightwheel Logistics BV');
    await seen(page, 'Alpha Installaties NV');
    await next(page);
    await expectStep(page, 'recall', 'call');
    await button('Call back').click();
    await typeInto(field(page, 'Reason'), 'Fails when warm');
    await dialog.getByRole('button', { name: 'Call back', exact: true }).click();
    await expectStep(page, 'recall', 'phone');
    // The customers who wait come first, by name.
    await button('Edit').first().click();
    await typeInto(field(page, 'Note'), 'Called, sends them back');
    await dialog.getByRole('switch', { name: /^Dealt with/ }).click();
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'recall', 'write');
    await button('Write to the customers').click();
    await typeInto(field(page, 'Subject'), 'Please send back your sensors');
    await typeInto(field(page, 'Message'), 'You received: {{goods}}');
    await button('Save and preview').click();
    await expectStep(page, 'recall', 'send');
    await page.getByRole('button', { name: /^Brightwheel Logistics BV/ }).click();
    // The text can be selected, so it is not in the semantics tree: ask the server for the same preview.
    const recalls = await (await request.get(`${api}/inventory/recalls?q=LS-2024-07`, { headers })).json();
    const preview = await request.get(`${api}/customers/mail-merge?recall_id=${recalls.items[0].id}`, { headers });
    const { audience } = await preview.json();
    expect(audience).toHaveLength(1);
    expect(audience[0].body).toContain('TUT-SENSOR Light sensor · LS-2024-07 · 6 pcs');
    await button('Confirm mailing').click();
    await dialog.getByRole('button', { name: 'Queue mailing', exact: true }).click();
    await expectStep(page, 'recall', 'answer');
    await takeMeThere(page);
    await button('Edit').first().click();
    await dialog.getByRole('switch', { name: /^Dealt with/ }).click();
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'recall', 'close');
    await seen(page, '2 of 2 dealt with');
    await button('Close the recall').click();
    await expectStep(page, 'recall', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 38: look ahead', async () => {
    const button = (name: string | RegExp) => page.getByRole('button', { name, exact: true });
    const dialog = page.getByRole('alertdialog');
    const save = () => dialog.getByRole('button', { name: 'Save', exact: true }).click();
    const plan = async (then: string) => {
      await takeMeThere(page);
      await button('Run planning').click();
      await expectStep(page, 'ahead', then);
    };
    await expectStep(page, 'ahead', 'forecast');
    await railTo(page, 'Production');
    await overviewTab(page);
    await button('Planning proposals').click();
    await button('Demand forecasts').click();
    await button('New forecast').click();
    await fillForecast(page, 'CONV-BELT-1M', 2, '20');
    await save();
    await expectStep(page, 'ahead', 'run');
    await plan('read');
    await seen(page, 'MOT-3P-055 · 3-Phase AC Motor');
    await next(page);
    await expectStep(page, 'ahead', 'supplier');
    await railTo(page, 'Purchasing');
    await overviewTab(page);
    await button('Suppliers').click();
    await page.getByRole('button', { name: /Voltaic Drives Ltd/ }).first().click();
    await expectStep(page, 'ahead', 'preferred');
    await button('Edit').nth(1).click();
    await dialog.getByRole('switch', { name: 'Preferred supplier' }).click();
    await save();
    await expectStep(page, 'ahead', 'again');
    await plan('closed');
    await seen(page, 'Voltaic Drives Ltd');
    await takeMeThere(page);
    await button('Add closure').click();
    await fillClosure(page, 10, 16);
    await save();
    await expectStep(page, 'ahead', 'earlier');
    await plan('order');
    await button('Take the order').click();
    await expectStep(page, 'ahead', 'sold', 60_000);
    await takeMeThere(page);
    await seen(page, 'Ordered: 5 · Still expected: 15');
    await next(page);
    await expectStep(page, 'ahead', 'automatic');
    await takeMeThere(page);
    await button('Automatic planning').click();
    await dialog.getByRole('switch', { name: 'Plan automatically' }).click();
    await save();
    await expectStep(page, 'ahead', 'done');
    await next(page);
    await expect(page.getByText('Chapter Look ahead complete', { exact: true })).toBeVisible();
    await startNextChapter(page);
  });

  await test.step('chapter 39: benches and work steps', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
    const dialog = page.getByRole('alertdialog');
    await expectStep(page, 'benches', 'first');
    await railTo(page, 'Production');
    await overviewTab(page);
    await button('Work centres').click();
    await button('Add work centre').click();
    await fillWorkCentre(page, 'BENCH-1', 'Assembly bench 1', '45');
    await expectStep(page, 'benches', 'second');
    await button('Add work centre').click();
    await fillWorkCentre(page, 'BENCH-2', 'Assembly bench 2', '45');
    await expectStep(page, 'benches', 'revision');
    await takeMeThere(page);
    await page.getByRole('tab', { name: 'Bill of materials' }).click();
    await button('New revision').click();
    await expectStep(page, 'benches', 'steps');
    await fillWorkStep(page, 0, 'Assemble', '60', '60');
    await fillWorkStep(page, 1, 'Test run', '0', '15');
    // Saving takes two requests and the step goes on after the first: hold the second to see that the buttons wait.
    let release = () => {};
    const held = new Promise<void>((resolve) => (release = resolve));
    const bom = /\/api\/v1\/boms\/[^/]+$/;
    await page.route(bom, async (route) => {
      if (route.request().method() === 'PUT') await held;
      await route.continue();
    });
    await button('Save draft').click();
    await expectStep(page, 'benches', 'activate');
    await expect(button('Save draft')).toBeDisabled();
    await expect(button('Activate')).toBeDisabled();
    release();
    await button('Activate').click();
    await expectStep(page, 'benches', 'cost');
    await page.unroute(bom);
    await button('Cost roll-up').click();
    await seen(page, '101,25');
    await typeInto(field(dialog, 'Quantity'), '10');
    await dialog.getByRole('button', { name: 'Calculate' }).click();
    await seen(page, '60,75');
    await dialog.getByRole('button', { name: 'Close' }).click();
    await next(page);
    await expectStep(page, 'benches', 'build');
    await takeMeThere(page);
    await button('Build for stock').click();
    await searchPick(page, 'Product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await button('Release to production').click();
    await expectStep(page, 'benches', 'start');
    await button('Start operation').scrollIntoViewIfNeeded();
    await page.getByRole('button', { name: 'Start operation', exact: true }).first().click();
    await expectStep(page, 'benches', 'finish');
    await page.getByRole('button', { name: 'Finish operation', exact: true }).first().click();
    await typeInto(field(dialog, 'Minutes worked'), '150');
    await dialog.getByRole('button', { name: 'Finish operation', exact: true }).click();
    await expectStep(page, 'benches', 'compare');
    await seen(page, '112,50');
    await next(page);
    await expectStep(page, 'benches', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 40: a full bench', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    await expectStep(page, 'fullBench', 'orders');
    await button('Release the two orders').click();
    await expectStep(page, 'fullBench', 'open');
    // The first free Monday can be more than a week away.
    await takeMeThere(page);
    await expectStep(page, 'fullBench', 'full');
    // The board has an arrow called Next too.
    await next(page, 1);
    await expectStep(page, 'fullBench', 'move');
    await button('Order of work').first().click();
    await expect(button('Find a free slot')).toHaveCount(4);
    // The third line is the assembly of the small order.
    const day = await findSlotOnThatDay(page, 2);
    await moveToBench(page, 'BENCH-2', day);
    await expectStep(page, 'fullBench', 'queue');
    await expect(button('Find a free slot')).toHaveCount(3);
    await dragWorkUp(page, 2, 1);
    await expectStep(page, 'fullBench', 'done');
    await button('Close').click();
    await next(page, 1);
    await startNextChapter(page);
  });

  await test.step('chapter 41: will they buy?', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
    const hall = 'Conveyors for the second hall';
    const form = page.getByRole('alertdialog');
    const board = async () => {
      await railTo(page, 'Opportunities');
      await overviewTab(page);
      await expect(chanceCard(page, hall)).toBeVisible();
    };
    await expectStep(page, 'chances', 'open');
    await railTo(page, 'Opportunities');
    await overviewTab(page);
    await segment(page, 'Board');
    await expectStep(page, 'chances', 'add');
    await button('Add to lead').click();
    await typeInto(field(form, 'Title'), hall);
    await searchPick(page, 'Customer', 'Brightwheel', /Brightwheel/);
    await typeInto(field(form, 'Expected value (€)'), '29000');
    await form.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'chances', 'call');
    await chanceCard(page, hall).click();
    // The activities are below everything else, once the page is there.
    await expect(button('New quotation')).toBeVisible();
    await button('Show control').click();
    await button('Schedule activity').click();
    // Over this long page a choice can take longer than `choose` waits: then it is already Call.
    await choose(page, /^To do|^Call/, 'Call');
    await typeInto(field(form, 'Summary'), 'How many conveyors do they need?');
    await form.getByRole('button', { name: 'Schedule activity', exact: true }).click();
    await expectStep(page, 'chances', 'called');
    await button('Mark done').click();
    await typeInto(form.getByRole('textbox'), 'Twenty, in two months');
    await form.getByRole('button', { name: 'Mark done', exact: true }).click();
    await expectStep(page, 'chances', 'qualify');
    await board();
    await dragChance(page, hall, 1);
    await expectStep(page, 'chances', 'quote');
    await chanceCard(page, hall).click();
    await expect(button('Schedule activity')).toBeVisible();
    // The page opens where it was left: at the activities.
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, -5000);
    await button('New quotation').click();
    await searchPick(page, 'Add product', 'CONV-BELT-1M', /^CONV-BELT-1M ·/);
    await typeInto(field(page, 'Quantity'), '20');
    await button('Save draft').click();
    await expectStep(page, 'chances', 'proposal');
    // The board stayed open behind the quotation, and reads the cards again when it is shown.
    await board();
    // Not by the number in the title: other tests leave opportunities in this column too.
    await expect(chanceCard(page.getByRole('group', { name: /^proposal, \d/ }), hall)).toBeVisible();
    await next(page);
    await expectStep(page, 'chances', 'lost');
    await chanceCard(page, 'Pump retrofit').getByRole('button', { name: 'Move to…' }).click();
    await page.getByRole('menuitem', { name: 'Move to lost' }).click();
    await typeInto(form.getByRole('textbox'), 'Chose a cheaper supplier');
    await form.getByRole('button', { name: 'OK', exact: true }).click();
    await expectStep(page, 'chances', 'accept');
    await takeMeThere(page);
    await button('Mark as sent').click();
    await button('Accepted').click();
    await expectStep(page, 'chances', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 42: who buys the most?', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
    const question = 'Who buys the most?';
    // The page is longer than the screen.
    const scroll = async (by: number) => {
      await page.mouse.move(640, 700);
      await page.mouse.wheel(0, by);
    };
    const run = async () => {
      await scroll(5000);
      await button('Run').click();
    };
    await expectStep(page, 'report', 'open');
    await railTo(page, 'Reports');
    await button('New report').click();
    await expectStep(page, 'report', 'count');
    // A drop-down is called after what is chosen in it.
    await choose(page, /^Customers$/, /^Orders$/);
    await button('Add grouping').click();
    // "Customer reference" is in the list too.
    await choose(page, /^Number$/, /^Customer$/);
    await button('Add column').click();
    await run();
    await expectStep(page, 'report', 'total');
    await button('Add column').click();
    await choose(page, /^Number$/, /^Total$/);
    // The last of the two: the first one belongs to the number of records.
    await expect(page.getByRole('button', { name: 'Count', exact: true })).toHaveCount(2);
    await button('Count').click();
    await page.getByRole('menuitem', { name: 'Sum', exact: true }).click();
    await button('Add sort').click();
    // The grouping above is on the customer too: wait for the new row.
    await expect(page.getByRole('checkbox', { name: 'Descending' })).toBeVisible();
    await button('Customer').click();
    await page.getByRole('menuitem', { name: 'Total (sum)', exact: true }).click();
    await page.getByRole('checkbox', { name: 'Descending' }).click();
    await run();
    await expectStep(page, 'report', 'chart');
    await choose(page, /^No chart$/, 'Pie');
    await scroll(5000);
    await button('Number of records (count)').click();
    await page.getByRole('menuitem', { name: 'Total (sum)', exact: true }).click();
    await run();
    await expectStep(page, 'report', 'save');
    await scroll(-9000);
    await typeInto(field(page, 'Name'), question);
    await page.getByRole('switch', { name: 'Share with everyone in the company' }).click();
    await scroll(5000);
    await button('Save').click();
    await expectStep(page, 'report', 'pdf');
    await button('Export PDF').click();
    await expectStep(page, 'report', 'mail');
    await takeMeThere(page);
    await button('New schedule').click();
    const form = page.getByRole('alertdialog');
    await typeInto(field(form, 'Name'), 'Best customers');
    await choose(page, /^Report$/, question);
    await form.getByRole('checkbox', { name: 'Admin User' }).click();
    await form.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'report', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 43: first things first', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
    const form = page.getByRole('alertdialog');
    // The window is longer than the screen.
    const scroll = async (by: number) => {
      await page.mouse.move(640, 400);
      await page.mouse.wheel(0, by);
      await page.waitForTimeout(500);
    };
    /** Adds an action and makes it one of `kind`: a new one is "Set priority", as the first one stays. */
    const addAction = async (kind: string) => {
      await scroll(5000);
      await button('Add action').click();
      const added = form.getByRole('button', { name: /Set priority$/ });
      await expect(added).toHaveCount(2);
      await added.last().click();
      await page.getByRole('menuitem', { name: kind, exact: true }).click();
      await scroll(5000);
    };
    await expectStep(page, 'urgent', 'open');
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await button('Helpdesk settings').click();
    await button('Automation rules').click();
    await expectStep(page, 'urgent', 'rule');
    await button('New rule').click();
    await typeInto(field(form, 'Name'), 'Standing still');
    await scroll(700);
    await typeInto(field(form, 'Subject contains'), 'stopped');
    await next(page);
    await expectStep(page, 'urgent', 'actions');
    await scroll(5000);
    await button('Add action').click();
    await choose(page, /^Priority$/, /^urgent$/);
    await addAction('Add tag');
    await typeInto(field(form, 'Tag').last(), 'breakdown');
    await next(page);
    await expectStep(page, 'urgent', 'mail');
    await addAction('Send e-mail');
    await typeInto(field(form, 'Subject'), 'We are on it: {ticket_number}');
    await typeInto(field(form, 'Message'), 'We call you within the hour.');
    await form.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'urgent', 'dryRun');
    await button('Try on a ticket').click();
    await searchPick(page, 'Ticket', 'CONV', /CONV-BELT-1M/);
    await form.getByRole('button', { name: 'Run test', exact: true }).click();
    await expectStep(page, 'urgent', 'monday');
    await form.getByRole('button', { name: 'Close', exact: true }).click();
    await page.getByRole('button', { name: 'Let three mails arrive' }).click();
    await expectStep(page, 'urgent', 'list');
    const found = await request.get(`${api}/tickets`, { headers, params: { limit: 200 } });
    await expect(found).toBeOK();
    const tickets = (await found.json()).items as { subject: string; priority: string; tags: string[] }[];
    const at = (subject: string) => tickets.findIndex((t) => t.subject === subject);
    expect(tickets[at('Conveyor stopped')]).toMatchObject({ priority: 'urgent', tags: ['breakdown'] });
    for (const other of ['Opening hours', 'Copy of an invoice']) {
      expect(tickets[at(other)]).toMatchObject({ priority: 'normal', tags: [] });
      expect(at('Conveyor stopped')).toBeLessThan(at(other));
    }
    await railTo(page, 'Helpdesk');
    await overviewTab(page);
    await button('All').click();
    await page.getByRole('button', { name: 'Conveyor stopped' }).first().click();
    await expectStep(page, 'urgent', 'read');
    await next(page);
    await expectStep(page, 'urgent', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 44: write it once', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
    const openTicket = async (subject: string) => {
      await railTo(page, 'Helpdesk');
      await overviewTab(page);
      await button('All').click();
      await page.getByRole('button', { name: subject }).first().click();
    };
    const write = async (title: string, text: string) => {
      await typeInto(field(page, 'Title'), title);
      await typeInto(field(page, /^Text/), text);
      await button('Save').click();
    };
    // The ticket of Maya stays open from the last chapter, without an article.
    await expectStep(page, 'once', 'open');
    await railTo(page, 'Knowledge base');
    await overviewTab(page);
    await button('New article').click();
    await expectStep(page, 'once', 'write');
    await choose(page, /Audience/, 'Customer portal');
    await write('My conveyor has stopped', 'Release the red button. Remove what is stuck. Switch it off and on again.');
    await expectStep(page, 'once', 'translate');
    await page.getByRole('tab', { name: 'Nederlands' }).click();
    await write('Mijn transportband staat stil', 'Draai de rode knop los. Haal weg wat klem zit. Zet hem uit en weer aan.');
    await expectStep(page, 'once', 'publish');
    await button('Publish').click();
    await expectStep(page, 'once', 'insert');
    await openTicket('Conveyor stopped');
    await button('Insert text').click();
    await expectStep(page, 'once', 'send');
    await button('Send').click();
    await expectStep(page, 'once', 'next');
    // What Maya gets is the article.
    const found = await request.get(`${api}/tickets`, { headers, params: { q: 'Conveyor stopped' } });
    await expect(found).toBeOK();
    const maya = (await found.json()).items.find((t: { subject: string }) => t.subject === 'Conveyor stopped');
    const ticket = await request.get(`${api}/tickets/${maya.id}`, { headers });
    await expect(ticket).toBeOK();
    expect(JSON.stringify((await ticket.json()).articles)).toContain('My conveyor has stopped\\n\\nRelease the red button.');
    await button('Let the mail arrive').click();
    await expectStep(page, 'once', 'find');
    await openTicket('Transportband start niet');
    await expectStep(page, 'once', 'again');
    await button('Insert text').click();
    // The browser only knows the text of a field that has the focus.
    await field(page, 'Message').click();
    await expect(field(page, 'Message')).toHaveValue(/^Mijn transportband staat stil\n\nDraai de rode knop los\./);
    await expectStep(page, 'once', 'done');
    await next(page);
    await startNextChapter(page);
  });

  await test.step('chapter 45: who still has to pay?', async () => {
    const button = (name: string) => page.getByRole('button', { name, exact: true }).last();
    /** What Bêta owes: too late by 1-30, 31-60, 61-90 and more days, and in all. */
    const owes = async () => {
      const r = await request.get(`${api}/accounting/aged-balances`, { headers, params: { partner_type: 'customer' } });
      const { partners } = (await r.json()) as { partners: { partner_name: string; total: string; overdue: string[] }[] };
      const row = partners.find((p) => p.partner_name === 'Bêta Industrie SA');
      // A zero comes as 0, an amount as 740.00.
      return [...(row?.overdue ?? []), row?.total].map(Number);
    };
    await expectStep(page, 'late', 'old');
    await button('Enter the old invoices').click();
    await expectStep(page, 'late', 'aged');
    expect(await owes()).toEqual([0, 1240, 0, 0, 1240]);
    await railTo(page, 'Accounting');
    await overviewTab(page);
    await segment(page, 'Aged balances');
    await expectStep(page, 'late', 'read');
    await next(page);
    await expectStep(page, 'late', 'pdf');
    await page.getByRole('cell', { name: 'Bêta Industrie SA' }).first().click();
    await button('Statement as PDF').click();
    await expectStep(page, 'late', 'mail');
    await button('Mail the statement').click();
    await expect(field(page, 'Send to')).toHaveValue('contact@beta.example');
    await button('Send').click();
    await expectStep(page, 'late', 'pays');
    await button('Close').click();
    await button('Receive the payment').click();
    await expectStep(page, 'late', 'book');
    await segment(page, 'Bank');
    await page.getByRole('button', { name: /BE68539007547034/ }).first().click();
    await button('Confirm').click();
    await expectStep(page, 'late', 'again');
    expect(await owes()).toEqual([0, 740, 0, 0, 740]);
    await segment(page, 'Aged balances');
    await expectStep(page, 'late', 'done');
    await next(page);
    await expect(page.getByRole('heading', { name: 'Chapter Who still has to pay? complete', exact: true })).toBeVisible();
  });
  await page.context().close();
});

const tutorialAttrKeys = [
  'relay_count',
  'fet_count',
  'digital_inputs',
  'analog_4_20ma_inputs',
  'rs485_ports',
  'i2c_bus',
  'licensed_outputs_tier',
];

async function cleanupAttributes(request: APIRequestContext, ctrlId: string) {
  const attrsRes = await request.get(`${api}/products/${ctrlId}/attributes`, { headers });
  if (attrsRes.ok()) {
    const existing = (await attrsRes.json()) as Array<{ key: string }>;
    const remaining = existing.filter((a) => !tutorialAttrKeys.includes(a.key));
    if (remaining.length !== existing.length) {
      await request.put(`${api}/products/${ctrlId}/attributes`, { headers, data: remaining });
    }
  }
  const defsRes = await request.get(`${api}/attribute-definitions`, {
    headers,
    params: { scope: 'product' },
  });
  if (defsRes.ok()) {
    const defs = (await defsRes.json()) as Array<{ id: string; key: string }>;
    for (const def of defs) {
      if (tutorialAttrKeys.includes(def.key)) {
        await request.delete(`${api}/attribute-definitions/${def.id}`, { headers });
      }
    }
  }
}

test('chapter 11 (standalone): custom product properties', async ({ page, request }) => {
  // Ensure PLC-BASE exists so the chapter starts directly at `intro` without depending on chapter 1.
  const existing = await request.get(`${api}/products`, { headers, params: { q: 'PLC-BASE' } });
  await expect(existing).toBeOK();
  let ctrl = (await existing.json()).items.find((i: { code: string }) => i.code === 'PLC-BASE');
  if (!ctrl) {
    const created = await request.post(`${api}/products`, {
      headers,
      data: { code: 'PLC-BASE', name: 'Standard PLC (10 Outputs)', product_type: 'purchased' },
    });
    await expect(created).toBeOK();
    ctrl = await created.json();
  }

  await cleanupAttributes(request, ctrl.id);

  try {
    await boot(page);
    await page.getByRole('button', { name: 'Account' }).click();
    await page.getByRole('menuitem', { name: 'Tutorial', exact: true }).click();
    for (let i = 0; i < 14; i++) {
      await page.getByRole('button', { name: 'Skip chapter' }).first().click();
    }
    // Skipped chapters keep a Start button of their own.
    const start = page
      .getByRole('group', { name: /^Custom product properties, / })
      .getByRole('button', { name: 'Start', exact: true });
    // Only what is near the screen is in the tree: go down in small steps, not past the chapter.
    await expect(async () => {
      if ((await start.count()) === 0) await page.mouse.wheel(0, 300);
      await expect(start).toBeVisible({ timeout: 500 });
    }).toPass({ timeout: 20_000 });
    await start.scrollIntoViewIfNeeded();
    await start.click();

    await expectStep(page, 'attributes', 'intro');
    await next(page);
    await expectStep(page, 'attributes', 'openAdmin');
    await railTo(page, 'Administration');
    await page.getByRole('button', { name: 'Attributes', exact: true }).click();

    for (const [step, key, label, kind] of [
      ['relays', 'relay_count', 'Relay outputs', 'Number'],
      ['fets', 'fet_count', 'PowerFET outputs', 'Number'],
      ['digitalInputs', 'digital_inputs', 'Digital inputs', 'Number'],
      ['analog420', 'analog_4_20ma_inputs', '4-20 mA analog inputs', 'Number'],
      ['rs485Ports', 'rs485_ports', 'RS-485 ports', 'Number'],
      ['i2cBus', 'i2c_bus', 'I2C peripheral bus', 'Yes/No'],
      ['licensedOutputs', 'licensed_outputs_tier', 'Licensed outputs tier', 'Number'],
    ] as const) {
      await expectStep(page, 'attributes', step);
      await page.getByRole('button', { name: 'New attribute' }).click();
      const dialog = page.getByRole('alertdialog');
      await expect(dialog).toBeVisible();
      await typeInto(field(dialog, 'Key'), key);
      await typeInto(field(dialog, 'Label'), label);
      if (kind !== 'Number') {
        await choose(page, /^Type/, kind);
      }
      await dialog.getByRole('button', { name: 'Save', exact: true }).click();
      await expect(dialog).toBeHidden();
    }

    await expectStep(page, 'attributes', 'openController');
    await railTo(page, 'Products');
    await typeInto(field(page, 'Search'), 'PLC-BASE');
    await page.getByRole('button', { name: /^PLC-BASE Standard PLC/ }).click();
    await expectStep(page, 'attributes', 'suitabilityTab');
    await page.getByRole('tab', { name: 'Suitability' }).click();
    await next(page);
    await expectStep(page, 'attributes', 'fillProperties');
    await typeInto(field(page, 'Relay outputs'), '4');
    await typeInto(field(page, 'PowerFET outputs'), '6');
    await typeInto(field(page, 'Digital inputs'), '8');
    await typeInto(field(page, '4-20 mA analog inputs'), '2');
    await typeInto(field(page, 'RS-485 ports'), '2');
    await choose(page, /^I2C peripheral bus/, 'Yes');
    await typeInto(field(page, 'Licensed outputs tier'), '10');
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expectStep(page, 'attributes', 'done');
    await next(page);
    await expect(page.getByText('Chapter Custom product properties complete', { exact: true })).toBeVisible();

    const attrsRes = await request.get(`${api}/products/${ctrl.id}/attributes`, { headers });
    await expect(attrsRes).toBeOK();
    expect(await attrsRes.json()).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ key: 'relay_count', kind: 'number', value: '4' }),
        expect.objectContaining({ key: 'fet_count', kind: 'number', value: '6' }),
        expect.objectContaining({ key: 'digital_inputs', kind: 'number', value: '8' }),
        expect.objectContaining({ key: 'analog_4_20ma_inputs', kind: 'number', value: '2' }),
        expect.objectContaining({ key: 'rs485_ports', kind: 'number', value: '2' }),
        expect.objectContaining({ key: 'i2c_bus', kind: 'boolean', value: 'true' }),
        expect.objectContaining({ key: 'licensed_outputs_tier', kind: 'number', value: '10' }),
      ]),
    );
  } finally {
    await cleanupAttributes(request, ctrl.id);
  }
});
