import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin } from './support';

// The web UI in the languages that come with it (ADR 0165): chosen before signing in, remembered, and with
// the company's own texts on top.

const language = '[data-target="interface-language"]';

test('the sign-in page, the shell and a module follow the chosen language', async ({ page }) => {
  const errors = attachErrorCollector(page);
  await page.goto('/app/login');
  const submit = page.locator('[data-target="login-submit"]');
  await expect(submit).toHaveText('Sign in');
  await expect(page.locator(`${language} option`)).toHaveText(['English', 'Nederlands', 'Français', 'Deutsch', 'Español']);

  await page.locator(language).selectOption('nl');
  await expect(submit).toHaveText('Aanmelden');
  await expect(page.locator('html')).toHaveAttribute('lang', 'nl');

  // The browser remembers it.
  await page.reload();
  await expect(submit).toHaveText('Aanmelden');
  await expect(page.locator(language)).toHaveValue('nl');

  await signInAsAdmin(page);
  const nav = page.locator('[data-target="module-nav"]');
  await expect(nav.locator('[data-target="nav-customers"]')).toContainText('Klanten');
  await expect(nav.locator('[data-target="nav-stock"]')).toContainText('Voorraad');
  await nav.locator('[data-target="nav-todo"]').click();
  await expect(page.getByRole('heading', { name: 'Taken', exact: true })).toBeVisible();

  // Also when the page is loaded again while signed in: the remembered session comes in later than the texts.
  await page.reload();
  await expect(nav.locator('[data-target="nav-customers"]')).toContainText('Klanten');
  await nav.locator('[data-target="nav-todo"]').click();

  // A message made after the click, in a handler outside the view.
  await page.locator('[data-target="todo-add-submit"]').click();
  await expect(page.locator('[data-target="todo-page"]')).toContainText('Een titel is verplicht.');

  // The open page follows a change, without loading it again.
  await page.locator('[data-target="todo-add-title"]').fill('Bellen');
  await page.locator(language).selectOption('fr');
  await expect(page.getByRole('heading', { name: 'Tâches', exact: true })).toBeVisible();
  await expect(page.locator('[data-target="todo-add-title"]')).toHaveValue('Bellen');
  await page.locator(language).selectOption('en');
  await expect(page.getByRole('heading', { name: 'To-do', exact: true })).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  errors.assertClean();
});

test('texts of the company lie on top of those of the web UI', async ({ page, request }) => {
  const catalogue = `${api}/admin/translations/web/de`;
  const put = await request.put(catalogue, { headers: asAdmin, data: { entries: { 'nav.customers': 'Kundschaft' } } });
  await expect(put).toBeOK();
  try {
    await signInAsAdmin(page);
    await page.locator(language).selectOption('de');
    const nav = page.locator('[data-target="module-nav"]');
    await expect(nav.locator('[data-target="nav-customers"]')).toContainText('Kundschaft');
    await expect(nav.locator('[data-target="nav-products"]')).toContainText('Produkte');
  } finally {
    await request.delete(catalogue, { headers: asAdmin });
  }
});

test('a customer chooses the language of the portal', async ({ page }) => {
  await page.goto('/app/portal');
  await expect(page.locator('[data-target="portal-brand"]')).toHaveText('TradoCraft Customer Portal');
  await page.locator(language).selectOption('es');
  await expect(page.locator('[data-target="portal-brand"]')).toHaveText('Portal de clientes de TradoCraft');
});

test('the company corrects an English text', async ({ page, request }) => {
  const catalogue = `${api}/admin/translations/web/en`;
  const put = await request.put(catalogue, { headers: asAdmin, data: { entries: { 'nav.customers': 'Clients' } } });
  await expect(put).toBeOK();
  try {
    await signInAsAdmin(page);
    await expect(page.locator('[data-target="module-nav"] [data-target="nav-customers"]')).toContainText('Clients');
  } finally {
    await request.delete(catalogue, { headers: asAdmin });
  }
});

test('signing in again without signing out loads the texts of that company', async ({ page }) => {
  let text = 'Company A';
  await page.route('**/api/v1/translations/web/nl', (route) =>
    route.fulfill({ json: { domain: 'web', language: 'nl', entries: { 'nav.customers': text }, shipped: {}, source: {} } }),
  );
  await signInAsAdmin(page);
  await page.locator(language).selectOption('nl');
  const customers = page.locator('[data-target="module-nav"] [data-target="nav-customers"]');
  await expect(customers).toContainText('Company A');

  text = 'Company B';
  // Back to the sign-in page inside the open page: loading it anew would start from nothing.
  await page.evaluate(() => {
    history.pushState({}, '', '/app/login');
    dispatchEvent(new PopStateEvent('popstate'));
  });
  await page.locator('[data-target="login-submit"]').click();
  await expect(customers).toContainText('Company B');
});

test('a language that cannot be loaded says so and can be tried again', async ({ page }) => {
  await page.route('**/app/i18n/nl.json', (route) => route.abort());
  await page.goto('/app/login');
  await page.locator(language).selectOption('nl');
  const failed = page.locator('[data-target="interface-language-failed"]');
  await expect(failed).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await page.unroute('**/app/i18n/nl.json');
  await failed.getByRole('button').click();
  await expect(page.locator('[data-target="login-submit"]')).toHaveText('Aanmelden');
  await expect(failed).toBeHidden();
  await expect(page.locator('html')).toHaveAttribute('lang', 'nl');
});

test('an open meeting form follows the language and keeps what was typed', async ({ page }) => {
  await signInAsAdmin(page);
  await openModule(page, 'nav-calendar', /\/app\/calendar/);
  await page.locator('[data-target="calendar-new"]').click();
  const form = page.locator('form[data-target="calendar-form-body"]');
  await form.locator('[data-target="calendar-form-title"]').fill('Overleg');
  await expect(form).toContainText('Title');
  // The dialog covers the header, so the choice is made without a mouse.
  await page.locator(language).evaluate((el: HTMLSelectElement) => {
    el.value = 'nl';
    el.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await expect(form).toContainText('Titel');
  await expect(form.locator('[data-target="calendar-form-title"]')).toHaveValue('Overleg');
  await expect(page.locator('[data-target="calendar-week"]')).toContainText('Ma ');
});
