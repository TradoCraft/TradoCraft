import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, signInAsAdmin } from './support';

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
