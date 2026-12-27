import { test } from '@playwright/test';
import { choose, expectStep, overviewTab, railTo, seen } from '../../../../e2e/tests/flutter';
import { Recorder } from '../../recorder';

test('chapter 30: the VAT return', async () => {
  const r = await Recorder.open();
  const { page } = r;
  page.setDefaultTimeout(60_000);
  const press = (name: string) => page.getByRole('button', { name, exact: true }).last().click();
  const either = (name: string) =>
    page.getByRole('checkbox', { name }).or(page.getByRole('radio', { name })).or(page.getByRole('button', { name })).first().click();
  // The month and the year of the filmed invoice, which may be older than today.
  const res = await fetch(`http://127.0.0.1:${process.env.E2E_API_PORT}/api/v1/customer-invoices?kind=invoice`, {
    headers: { 'x-dev-user': 'admin@example.com' },
  });
  if (!res.ok) throw new Error(`customer invoices: ${res.status}`);
  const sale = ((await res.json()) as { customer_name: string; document_date: string }[]).find((d) => d.customer_name.includes('Brightwheel'));
  if (!sale) throw new Error('no invoice to Brightwheel');
  const year = sale.document_date.slice(0, 4);
  const month = new RegExp(`^${Number(sale.document_date.slice(5, 7))} \\(`);
  await expectStep(page, 'vat', 'open');
  await railTo(page, 'Accounting');
  await overviewTab(page);
  await page.waitForTimeout(1500);
  await r.roll();
  await r.beat('start', async () => {}, 2000);
  await r.beat('open', async () => {
    await either('Financial reports');
    await page.waitForTimeout(1500);
    await either('VAT return (Belgium)');
    await expectStep(page, 'vat', 'month');
  }, 3000);
  await r.beat('month', async () => {
    if (!(await page.getByRole('button', { name: `Fiscal year ${year}`, exact: true }).isVisible())) await choose(page, /^Fiscal year/, year);
    await choose(page, /^From period/, month);
    await page.waitForTimeout(800);
    await choose(page, /^To period/, month);
    await expectStep(page, 'vat', 'sales');
  }, 2500);
  await r.beat('sales', async () => {
    await page.waitForTimeout(5500);
    await press('Next');
    await expectStep(page, 'vat', 'behind');
  }, 800);
  await r.beat('behind', async () => {
    await page.getByRole('cell', { name: '59', exact: true }).click();
    await expectStep(page, 'vat', 'result');
    await seen(page, 'TUT-INV-003');
  }, 4000);
  await r.beat('result', async () => {
    await press('Close');
    await page.waitForTimeout(7000);
    await press('Next');
    await expectStep(page, 'vat', 'clients');
  }, 800);
  await r.beat('clients', async () => {
    await either('Client listing (Belgium)');
    await page.waitForTimeout(1500);
    await choose(page, /^Calendar year/, year);
    await expectStep(page, 'vat', 'listing');
    await seen(page, 'BE0123456749');
    await page.waitForTimeout(4000);
    await press('Next');
    await expectStep(page, 'vat', 'done');
  }, 10000);
  await r.cut({ last: true });
});
