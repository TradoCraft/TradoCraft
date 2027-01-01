import { expect, Locator, Page } from '@playwright/test';
import { API_PORT } from '../playwright.config';

/**
 * Waits until the element has stayed in the same place for a few reads. Right after a save or a reload the
 * screen is rebuilt and the semantics tree can still show the old layout, so a click on coordinates taken
 * from it lands on whatever sits there now (another field, or a drop-down that then opens over the page).
 */
export async function settled(el: Locator, reads = 4, every = 100) {
  const page = el.page();
  let last = '';
  let same = 0;
  await expect(async () => {
    const box = await el.boundingBox({ timeout: 2_000 });
    const now = box ? [box.x, box.y, box.width, box.height].map(Math.round).join(',') : '';
    same = now !== '' && now === last ? same + 1 : 0;
    last = now;
    if (same < reads) {
      await page.waitForTimeout(every);
      throw new Error(`${el} is still moving (${now})`);
    }
  }).toPass({ timeout: 20_000 });
}

/**
 * Replaces the content of a Flutter text field. Playwright's fill() sets the DOM value without the
 * key events Flutter's text editing listens to, so real key presses are used. Flutter attaches its
 * editing connection a moment after the click and keys typed before that are lost, hence the pauses;
 * the result is checked, and a failed attempt starts by clearing the field again.
 * `refocus`: blur first. After a pick from its own list a field is still focused as far as Flutter is
 * concerned, so a plain click would keep the keys going to a stale element. A failed attempt also
 * blurs first.
 */
export async function typeInto(field: Locator, text: string, opts: { refocus?: boolean } = {}) {
  const page = field.page();
  let attempt = 0;
  await expect(async () => {
    await settled(field);
    if (opts.refocus || attempt > 0) {
      await field.evaluate((e) => (e as HTMLElement).blur());
      await page.waitForTimeout(300);
    }
    attempt++;
    await field.click();
    await expect(field).toBeFocused({ timeout: 1_000 });
    await page.waitForTimeout(300);
    await page.keyboard.press('ControlOrMeta+A');
    await page.keyboard.press('Backspace');
    await page.waitForTimeout(100);
    await page.keyboard.type(text, { delay: 25 });
    await page.waitForTimeout(300);
    await expect(field).toHaveValue(text, { timeout: 1_000 });
  }).toPass({ timeout: 30_000 });
}

/** Opens a drop-down (a button whose name starts with `button`) and picks an option from its menu. */
export async function choose(page: Page, button: string | RegExp, option: string | RegExp) {
  // A drop-down whose options come from the server (locations, zones, divisions) has no items until the
  // answer arrives, and a tap on it then opens nothing; the menu does not fill in afterwards. So open it
  // again until the option is really there, instead of tapping once and hoping the data has loaded.
  await expect(async () => {
    await page.getByRole('button', { name: button }).click({ timeout: 15_000 });
    try {
      await page.getByRole('menuitem', { name: option }).click({ timeout: 3_000 });
    } catch (e) {
      // A menu that is open but lacks the option must be closed first; with no menu open, Escape would
      // close the dialog the field is in (a disabled field opens nothing), so only press it for a menu.
      if ((await page.getByRole('menuitem').count()) > 0) await page.keyboard.press('Escape');
      throw e;
    }
  }).toPass({ timeout: 45_000 });
}

/** Types into a search box and picks the suggestion whose label is `result` (a button under the box). */
export async function searchPick(page: Page, label: string, query: string, result: string | RegExp = query, nth = 0) {
  const suggestion = page.getByRole('button', { name: result }).first();
  // The box can swallow a query typed right after the previous pick: alternate between a plain click and a
  // blur-first click until the suggestions show.
  let tries = 0;
  await expect(async () => {
    await typeInto(field(page, label).nth(nth), query, { refocus: tries++ % 2 === 1 });
    await suggestion.click({ timeout: 3_000 });
  }).toPass({ timeout: 45_000 });
}

/** Picks a ledger account by its code. The name of the field gets the hint "Code or name" once it has the focus. */
export async function pickAccount(page: Page, label: string, code: string) {
  const box = page
    .getByRole('textbox', { name: new RegExp(`^${label}( Code or name)?$`) })
    .and(page.locator('[data-semantics-role="text-field"]'))
    .first();
  await expect(async () => {
    await typeInto(box, code);
    await page.getByRole('button', { name: new RegExp(`^${code}`) }).first().click({ timeout: 3_000 });
  }).toPass({ timeout: 45_000 });
}

/**
 * A text field by its exact label ("Code" must not also match "Barcode"), or by a pattern.
 * Flutter leaves the raw inputs of earlier forms in the page, with the same names: those are left out.
 */
export const field = (scope: Page | Locator, label: string | RegExp) =>
  scope
    .getByRole('textbox', { name: label, exact: true })
    .and(scope.locator('[data-semantics-role="text-field"]'));

/** Opens the Flutter web app and turns on its accessibility tree. */
export async function openApp(page: Page) {
  // A refused API call is often the real reason a later step never appears: say so in the test output.
  page.on('response', async (r) => {
    if (r.url().includes('/api/v1/') && r.status() >= 400) {
      const body = await r.text().catch(() => '');
      console.log(`API ${r.status()} ${r.request().method()} ${new URL(r.url()).pathname}: ${body.slice(0, 300)}`);
    }
  });
  await page.goto('/');
  await page.waitForSelector('flt-glass-pane', { state: 'attached', timeout: 60_000 });
  // Flutter draws to a canvas; the semantics tree (what Playwright sees) is off until asked for.
  await page.evaluate(() => (document.querySelector('flt-semantics-placeholder') as HTMLElement)?.click());
}

/** Opens the app and signs in as a development user. */
export async function boot(page: Page, user = 'admin') {
  await openApp(page);
  await typeInto(page.getByRole('textbox', { name: 'Server' }), `http://127.0.0.1:${API_PORT}`);
  await page.getByRole('checkbox', { name: user, exact: true }).click();
  // The page rebuilds while it asks the server which environment it is: press Sign in until it is gone.
  const signIn = page.getByRole('button', { name: 'Sign in' });
  await expect(async () => {
    if (await signIn.isVisible()) await signIn.click({ timeout: 2_000 });
    await expect(signIn).toBeHidden({ timeout: 2_000 });
  }).toPass({ timeout: 30_000 });
}

/** All text currently exposed by the semantics tree (labels and visible text), for diagnostics. */
export async function tree(page: Page): Promise<string> {
  return page.evaluate(() =>
    Array.from(document.querySelectorAll('flt-semantics'))
      .map((e) => {
        const el = e as HTMLElement;
        const t = el.getAttribute('aria-label') || el.innerText?.split('\n')[0] || '';
        return `${el.getAttribute('role') ?? '-'} | ${t}`;
      })
      .filter((s) => s.split('| ')[1])
      .concat(
        Array.from(document.querySelectorAll('input, textarea')).map(
          (e) => `input | ${e.getAttribute('aria-label') ?? ''} = ${(e as HTMLInputElement).value}`,
        ),
      )
      .join('\n'),
  );
}

import fs from 'node:fs';
import path from 'node:path';

const arb: Record<string, string> = JSON.parse(
  fs.readFileSync(path.resolve(__dirname, '../../app/lib/l10n/app_en.arb'), 'utf8'),
);
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/** The English narrator text of a step, read from the app's own strings (key tut<Chapter><Step><Part>). */
export function tutorialText(chapter: string, stepId: string, part: 'Title' | 'Body' | 'Hint' = 'Title'): string {
  const key = `tut${cap(chapter)}${cap(stepId)}${part}`;
  if (!(key in arb)) throw new Error(`no string ${key}`);
  return arb[key];
}

/** Waits until the narrator card shows this step (its title), so the test follows the tutorial step by step. */
export async function expectStep(page: Page, chapter: string, stepId: string, timeout = 20_000) {
  await expect(page.getByText(tutorialText(chapter, stepId), { exact: true }).first()).toBeVisible({ timeout });
}

/** The application group (string key) whose rail holds each module; see `appGroups` in the app. */
const GROUP_OF: Record<string, string> = {
  Opportunities: 'appGroupSales',
  Quotations: 'appGroupSales',
  Deliveries: 'appGroupSales',
  "Knowledge base": "appGroupService",
  Helpdesk: 'appGroupService',
  Receiving: 'appGroupService',
  'Repair intake': 'appGroupService',
  Repairs: 'appGroupService',
  Jobs: 'appGroupService',
  Production: 'appGroupOperations',
  Stock: 'appGroupOperations',
  Customers: 'appGroupMasterData',
  Products: 'appGroupMasterData',
  Purchasing: 'appGroupBackOffice',
  Finance: 'appGroupBackOffice',
  Accounting: 'appGroupBackOffice',
  Administration: 'appGroupInsight',
  Calendar: 'appGroupInsight',
  Reports: 'appGroupInsight',
};

/**
 * Opens a module from the navigation rail. The rail only lists the modules of the active application
 * group, so when the module is not in it, switch to its group first (the application switcher).
 */
export async function railTo(page: Page, module: string) {
  const tab = page.getByRole('tab', { name: module, exact: true });
  const groupKey = GROUP_OF[module];
  if (groupKey && !(await tab.isVisible())) {
    await page.getByRole('button', { name: arb.appSwitcherTooltip, exact: true }).click();
    await page.getByRole('button', { name: arb[groupKey], exact: true }).click();
  }
  await tab.click();
}

/** The workspace's "Overview" tab: the module's list under the open records. */
export async function overviewTab(page: Page) {
  await page.getByRole('button', { name: 'Overview', exact: true }).click();
}

/** The narrator's "Take me there": goes to the screen a step is about (the app's rail is not reachable from every page). */
export async function takeMeThere(page: Page) {
  const button = page.getByRole('button', { name: 'Take me there' });
  await expect(button).toHaveCount(1);
  await button.click();
}

/**
 * Presses Next on the narrator card (for explanation-only steps). `others` is how many buttons of the page itself are
 * called Next too, such as the arrow of a planning board; the card lies on top, so its button comes last.
 */
export async function next(page: Page, others = 0) {
  // While the card cross-fades between two steps both of them expose a Next button for a moment.
  const button = page.getByRole('button', { name: 'Next', exact: true });
  await expect(button).toHaveCount(1 + others);
  await button.last().click();
}

/** Debugging aid: E2E_DUMP=1 writes the accessibility tree and a screenshot to e2e/dump/<tag>.* */
export async function dump(page: Page, tag: string) {
  if (!process.env.E2E_DUMP) return;
  fs.mkdirSync(path.resolve(__dirname, '../dump'), { recursive: true });
  fs.writeFileSync(path.resolve(__dirname, `../dump/${tag}.txt`), await tree(page));
  await page.screenshot({ path: path.resolve(__dirname, `../dump/${tag}.png`) });
}

/** Closes a finished chapter's card by starting the next chapter. */
export async function startNextChapter(page: Page) {
  const button = page.getByRole('button', { name: 'Start next chapter' });
  await expect(button).toBeVisible();
  await button.click();
}

/**
 * In an open date picker, picks the 15th (or another `date`) of `months` months after the shown one, which is that of a week from now
 * (`ahead` days). The pickers that open today (`ahead` 0) take the date in UTC, as the server does, unless `utc` is off.
 * While the calendar slides, both months are there: each slide has to end before the next click.
 */
export async function pickLaterMonth(page: Page, months: number, ahead = 7, date = 15, utc = ahead === 0) {
  const shown = new Date();
  if (utc) shown.setMinutes(shown.getMinutes() + shown.getTimezoneOffset());
  shown.setDate(shown.getDate() + ahead);
  const day = (month: number) => {
    const d = new Date(shown.getFullYear(), shown.getMonth() + month, date);
    const name = d.toLocaleString('en', { month: 'long' });
    return page.getByRole('button', { name: new RegExp(`^${date}, .*${name} ${date}, ${d.getFullYear()}`) });
  };
  for (let i = 1; i <= months; i++) {
    await page.getByRole('button', { name: 'Next month' }).click();
    await expect(day(i - 1)).toHaveCount(0);
    await expect(day(i)).toBeVisible();
  }
  await day(months).click();
}

/**
 * What a wedge scanner does: types the code and presses Enter. The field keeps the focus after a scan, so
 * only the first one clicks it: a click on a focused field would send the keys to a stale element.
 */
export async function scan(page: Page, label: string, code: string) {
  // An empty field has its hint in its name too.
  const input = field(page, new RegExp(`^${label}`));
  await expect(input).toBeVisible();
  const focused = await expect(input).toBeFocused({ timeout: 3_000 }).then(() => true, () => false);
  if (focused) {
    await page.keyboard.type(code, { delay: 25 });
    await expect(input).toHaveValue(code);
  } else {
    await typeInto(input, code);
  }
  await page.keyboard.press('Enter');
}

/** Waits for a text; rows and cards are one label in the semantics tree, which getByText does not look in. */
export async function seen(page: Page, text: string) {
  await expect.poll(() => tree(page), { timeout: 15_000 }).toContain(text);
}

/** Draws a signature on the pad of the open signature dialog; its label is as big as the pad. */
export async function drawSignature(page: Page) {
  const box = await page.getByText('Sign here').boundingBox();
  if (!box) throw new Error('no signature pad');
  const at = (x: number, y: number) => [box.x + x, box.y + box.height - y] as const;
  await page.mouse.move(...at(40, 40));
  await page.mouse.down();
  for (let i = 1; i <= 70; i++) {
    const height = 45 * (1 - i / 95);
    await page.mouse.move(...at(40 + i * 3.6 + 13 * Math.sin(i / 1.6), 80 - height * Math.cos(i / 1.6)));
  }
  await page.mouse.up();
}

/** In the window for a new forecast, fills in what is expected of a product in the month so many months from now. */
export async function fillForecast(page: Page, code: string, months: number, quantity: string) {
  await searchPick(page, 'Product', code, new RegExp(`^${code} ·`));
  const now = new Date();
  const month = new Date(now.getFullYear(), now.getMonth() + months).toLocaleString('en', { month: 'long', year: 'numeric' });
  await choose(page, /First period/, month);
  await typeInto(field(page, 'Expected per period'), quantity);
}

/** In the window for a new closure of a supplier, chooses the days `from` to `until` of next month. */
export async function fillClosure(page: Page, from: number, until: number) {
  const ok = () => page.getByRole('button', { name: 'OK', exact: true }).click();
  await page.getByRole('button', { name: /^From / }).click();
  // This calendar opens on the day of the computer itself.
  await pickLaterMonth(page, 1, 0, from, false);
  await ok();
  // The end moved along to that day, so its calendar opens in the right month.
  await page.getByRole('button', { name: /^Until / }).click();
  await page.getByRole('button', { name: new RegExp(`^${until}, `) }).click();
  await ok();
}

/** In the window for a new work centre, fills in its code, name and cost per hour, and saves it. */
export async function fillWorkCentre(page: Page, code: string, name: string, cost: string) {
  const dialog = page.getByRole('alertdialog');
  await typeInto(field(dialog, 'Code'), code);
  await typeInto(field(dialog, 'Name'), name);
  await typeInto(field(dialog, 'Cost per hour'), cost);
  await dialog.getByRole('button', { name: 'Save', exact: true }).click();
}

/** Adds a step to the routing of a draft, as line `index` (from 0), on the work centre that is proposed. */
export async function fillWorkStep(page: Page, index: number, name: string, setup: string, run: string) {
  await page.getByRole('button', { name: 'Add operation' }).click();
  await expect(page.getByRole('button', { name: 'Move down' })).toHaveCount(index + 1);
  for (const [column, text] of [['Operation', name], ['Setup (min)', setup], ['Run per unit (min)', run]]) {
    await typeInto(field(page, `${column} ${index + 1}`), text);
  }
}

/** In the open list of a work centre: the day it shows, from its chip ("Mon 4 Jan"). */
async function queueDay(page: Page): Promise<Date> {
  const chip = /\bMon (\d+) ([A-Z][a-z]{2})\b/;
  await expect.poll(async () => chip.test(await tree(page))).toBe(true);
  const [, day, month] = (await tree(page)).match(chip)!;
  const now = new Date();
  const found = new Date(`${day} ${month} ${now.getFullYear()}`);
  // A Monday in January, seen in December.
  if (found.getTime() < now.getTime() - 7 * 86_400_000) found.setFullYear(now.getFullYear() + 1);
  return found;
}

/**
 * Looks for a free slot for line `index` (from 0) of the list of a work centre, not before the day of that list.
 * Returns that day as the window writes it ("Mon 4 Jan").
 */
export async function findSlotOnThatDay(page: Page, index: number): Promise<string> {
  const day = await queueDay(page);
  await page.getByRole('button', { name: 'Find a free slot' }).nth(index).click();
  await page.getByRole('button', { name: /^Not before / }).click();
  const month = day.toLocaleString('en', { month: 'long' });
  const cell = page.getByRole('button', { name: new RegExp(`^${day.getDate()}, .*${month} ${day.getDate()}, ${day.getFullYear()}`) });
  const monthsAhead = (day.getFullYear() - new Date().getFullYear()) * 12 + day.getMonth() - new Date().getMonth();
  for (let i = 0; i < monthsAhead; i++) await page.getByRole('button', { name: 'Next month' }).click();
  await cell.click();
  await page.getByRole('button', { name: 'OK', exact: true }).click();
  return `Mon ${day.getDate()} ${day.toLocaleString('en', { month: 'short' })}`;
}

/**
 * In the window with free slots, moves the work to `bench` on `day`. The window first looks from today on, with the
 * benches in another order: so this waits for the day, and takes the button in the row of the bench itself.
 */
export async function moveToBench(page: Page, bench: string, day: string) {
  await page
    .getByRole('group', { name: new RegExp(`^${bench} · .*\\s${day}`) })
    .getByRole('button', { name: 'Move here' })
    .click();
}

/** Drags line `from` of the list of a work centre by its handle to the place of line `to` (both from 0, upwards). */
export async function dragWorkUp(page: Page, from: number, to: number) {
  const row = async (i: number) => (await page.getByRole('button', { name: 'Find a free slot' }).nth(i).boundingBox())!;
  const [start, end] = [await row(from), await row(to)];
  // The handle has no name of its own; the list is 560 wide, with the handle left and the button right.
  const x = start.x + start.width / 2 - 527;
  await page.mouse.move(x, start.y + start.height / 2);
  await page.mouse.down();
  // Slowly: the lines make room while the pointer passes.
  for (let i = 1; i <= 12; i++) {
    await page.mouse.move(x, start.y + start.height / 2 + ((end.y - start.y - 10) * i) / 12);
    await page.waitForTimeout(40);
  }
  await page.waitForTimeout(300);
  await page.mouse.up();
}

/** The card with this title on the board of opportunities. */
export const chanceCard = (page: Page | Locator, title: string) => page.getByRole('group', { name: new RegExp(`^O\\d+-\\d+ ${title}`) });

/** Holds the card with this title for a moment and drags it `columns` columns to the right. */
export async function dragChance(page: Page, title: string, columns: number) {
  const card = chanceCard(page, title);
  await settled(card);
  const box = (await card.boundingBox())!;
  const x = box.x + box.width / 2;
  const y = box.y + box.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.waitForTimeout(500);
  for (let i = 1; i <= 15; i++) {
    await page.mouse.move(x + (300 * columns * i) / 15, y + (20 * i) / 15);
    await page.waitForTimeout(40);
  }
  await page.waitForTimeout(300);
  await page.mouse.up();
}
