import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

test.describe('Phase 1 — Core Commercial & Supply-Chain Loop', () => {
  test('purchasing PO -> goods receipt -> supplier invoice 3-way match -> approve', async ({
    page,
    request,
  }) => {
    const errors = attachErrorCollector(page);
    const suffix = Date.now().toString(36).toUpperCase();

    // Ensure a warehouse with an active location, a supplier, and a product exist via API.
    const whRes = await request.get(`${api}/inventory/warehouses`, { headers: asAdmin });
    expect(whRes.ok(), await whRes.text()).toBeTruthy();
    let warehouses = (await whRes.json()) as Array<{
      id: string;
      code: string;
      active: boolean;
      locations: Array<{ id: string; code: string; active: boolean }>;
    }>;
    if (!warehouses.some((w) => w.active && w.locations.some((l) => l.active))) {
      const createdWhRes = await request.post(`${api}/inventory/warehouses`, {
        headers: asAdmin,
        data: { code: `WH${suffix.slice(-4)}`, name: `E2E Warehouse ${suffix}`, kind: 'warehouse' },
      });
      expect(createdWhRes.ok(), await createdWhRes.text()).toBeTruthy();
      const refreshed = await request.get(`${api}/inventory/warehouses`, { headers: asAdmin });
      expect(refreshed.ok(), await refreshed.text()).toBeTruthy();
      warehouses = await refreshed.json();
    }
    const activeWh = warehouses.find((w) => w.active && w.locations.some((l) => l.active))!;
    const activeLoc = activeWh.locations.find((l) => l.active)!;

    const supRes = await request.get(`${api}/suppliers`, { headers: asAdmin });
    expect(supRes.ok(), await supRes.text()).toBeTruthy();
    let suppliers = (await supRes.json()) as Array<{ id: string; name: string }>;
    if (suppliers.length === 0) {
      const newSup = await request.post(`${api}/suppliers`, {
        headers: asAdmin,
        data: { name: `E2E Supplier ${suffix}`, country: 'BE' },
      });
      expect(newSup.ok(), await newSup.text()).toBeTruthy();
      suppliers = [await newSup.json()];
    }
    const supplier = suppliers[0];

    const prodRes = await request.get(`${api}/products?active=true&limit=10`, { headers: asAdmin });
    expect(prodRes.ok(), await prodRes.text()).toBeTruthy();
    const prodPage = (await prodRes.json()) as {
      items: Array<{ id: string; code: string; name: string }>;
    };
    expect(prodPage.items.length).toBeGreaterThan(0);
    const product = prodPage.items[0];

    // Create a PO via API so line & pricing match cleanly, then drive the lifecycle in UI.
    const poRes = await request.post(`${api}/purchase-orders`, {
      headers: asAdmin,
      data: {
        supplier_id: supplier.id,
        notes: `E2E PO ${suffix}`,
        lines: [
          {
            product_id: product.id,
            quantity: '5',
            unit_price: '12.00',
            vat_rate: '21',
          },
        ],
      },
    });
    expect(poRes.ok(), await poRes.text()).toBeTruthy();
    const po = (await poRes.json()) as { id: string; number: string };

    await signInAsAdmin(page);

    await test.step('Purchasing hub -> Purchase Orders segment -> PO detail', async () => {
      await openModule(page, 'nav-purchasing', /\/app\/purchasing$/);
      await expect(page.locator('[data-target="purchasing-hub"]')).toBeVisible();
      await page.locator('[data-target="purchasing-segments-orders"]').click();
      await expect(page.locator('[data-target="po-list-page"]')).toBeVisible();
      await expect(page.locator(`[data-target="po-row-${po.number}"]`)).toBeVisible();

      await page.locator(`[data-target="po-row-${po.number}"]`).click();
      await expect(page).toHaveURL(new RegExp(`/app/purchase-orders/${po.id}$`));
      await expect(page.locator('[data-target="po-detail-page"]')).toBeVisible();
      await expect(page.locator('[data-target="po-detail-status"]')).toContainText('Draft');

      await page.locator('[data-target="po-approve"]').click();
      await expect(page.locator('[data-target="po-detail-status"]')).toContainText('Approved');

      await page.locator('[data-target="po-send"]').click();
      await expect(page.locator('[data-target="po-detail-status"]')).toContainText('Sent');
    });

    await test.step('Receive goods into warehouse and inspect Goods Receipt detail', async () => {
      await page.locator('[data-target="po-receive"]').click();
      await expect(page.locator('[data-target="po-receive-modal"]')).toBeVisible();
      await page
        .locator('[data-target="po-receive-location"]')
        .selectOption(`${activeWh.id}|${activeLoc.id}`);
      await page.locator('[data-target="po-receive-submit"]').click();

      await expect(page.locator('[data-target="po-detail-status"]')).toContainText('Received');
      await expect(page.locator('[data-target="po-receive-last-banner"]')).toBeVisible();

      await page.locator('[data-target="po-receive-last-link"]').click();
      await expect(page).toHaveURL(/\/app\/goods-receipts\//);
      await expect(page.locator('[data-target="gr-detail-page"]')).toBeVisible();
      await expect(page.locator('[data-target="gr-lines-table"]')).toBeVisible();

      await page.locator('[data-target="gr-open-po"]').click();
      await expect(page).toHaveURL(new RegExp(`/app/purchase-orders/${po.id}$`));
    });

    await test.step('Create supplier invoice from PO -> 3-way match -> approve', async () => {
      await page.locator('[data-target="po-create-invoice"]').click();
      await expect(page).toHaveURL(new RegExp(`/app/finance\\?tab=invoices&po=${po.id}$`));
      await expect(page.locator('[data-target="finance-page"]')).toBeVisible();
      await expect(page.locator('[data-target="supplier-invoices-po-filter"]')).toBeVisible();

      await page.locator('[data-target="supplier-invoice-new-for-po"]').click();
      await expect(page.locator('[data-target="new-supplier-invoice-modal"]')).toBeVisible();
      await page.locator('[data-target="new-sinv-number"]').fill(`SINV-${suffix}`);
      await page.locator('[data-target="new-sinv-submit"]').click();

      await expect(page).toHaveURL(/\/app\/supplier-invoices\//);
      await expect(page.locator('[data-target="supplier-invoice-detail-page"]')).toBeVisible();
      await expect(page.locator('[data-target="supplier-invoice-match-report"]')).toBeVisible();

      await page.locator('[data-target="inv-submit-match"]').click();
      await expect(page.locator('[data-target="inv-detail-status"]')).toContainText('Matched');

      await page.locator('[data-target="inv-approve"]').click();
      const overrideModal = page.locator('[data-target="inv-override-modal"]');
      if (await overrideModal.isVisible()) {
        await page.locator('[data-target="inv-override-reason"]').fill('Approved in E2E');
        await page.locator('[data-target="inv-override-submit"]').click();
      }
      await expect(page.locator('[data-target="inv-detail-status"]')).toContainText('Approved');

      // Payments are registered and matched in accounting; there is no marking paid here.
      await expect(page.locator('[data-target="inv-mark-paid"]')).toHaveCount(0);
    });

    errors.assertClean();
  });

  test('inventory, order stock & delivery panels, delivery settings, and shipping requests', async ({
    page,
    request,
  }) => {
    const errors = attachErrorCollector(page);
    const ordersRes = await request.get(`${api}/orders?limit=5`, { headers: asAdmin });
    expect(ordersRes.ok(), await ordersRes.text()).toBeTruthy();
    const orderPage = (await ordersRes.json()) as {
      items: Array<{ id: string; number: string }>;
    };

    const prodRes = await request.get(`${api}/products?active=true&limit=5`, { headers: asAdmin });
    expect(prodRes.ok(), await prodRes.text()).toBeTruthy();
    const prodPage = (await prodRes.json()) as { items: Array<{ id: string }> };
    const productId = prodPage.items[0]?.id;

    await signInAsAdmin(page);

    await test.step('Inventory hub, warehouses, cycle counts, and product stock page', async () => {
      await openModule(page, 'nav-stock', /\/app\/stock$/);
      await expect(page.locator('[data-target="stock-page"]')).toBeVisible();
      await expect(page.locator('[data-target="stock-segments"]')).toBeVisible();

      await page.locator('[data-target="stock-nav-warehouses"]').click();
      await expect(page).toHaveURL(/\/app\/stock\/warehouses$/);
      await expect(page.locator('[data-target="warehouses-page"]')).toBeVisible();
      await expect(page.locator('[data-target="warehouses-list"]')).toBeVisible();

      await page.locator('[data-target="warehouses-back"]').click();
      await expect(page).toHaveURL(/\/app\/stock$/);
      await page.locator('[data-target="stock-nav-counts"]').click();
      await expect(page).toHaveURL(/\/app\/stock\/counts$/);
      await expect(page.locator('[data-target="stock-counts-page"]')).toBeVisible();
      await page.locator('[data-target="count-create"]').click();
      await expect(page.locator('[data-target="count-create-modal"]')).toBeVisible();
      await page.locator('[data-target="count-create-submit"]').click();
      await expect(page).toHaveURL(/\/app\/stock\/counts\//);
      await expect(page.locator('[data-target="count-detail-page"]')).toBeVisible();

      if (productId) {
        await openModule(page, 'nav-stock', /\/app\/stock$/);
        const productLink = page.locator('[data-target^="stock-product-row-"] a').first();
        await expect(productLink).toBeVisible();
        await productLink.click();
        await expect(page).toHaveURL(/\/app\/stock\/products\//);
        await expect(page.locator('[data-target="product-stock-page"]')).toBeVisible();
      }
    });

    await test.step('Delivery notes, closure settings, and shipping requests', async () => {
      await openModule(page, 'nav-delivery', /\/app\/delivery$/);
      await expect(page.locator('[data-target="deliveries-page"]')).toBeVisible();
      await page.locator('[data-target="delivery-settings-link"]').click();
      await expect(page).toHaveURL(/\/app\/delivery\/settings$/);
      await expect(page.locator('[data-target="delivery-settings-page"]')).toBeVisible();
      await expect(page.locator('[data-target="delivery-settings-save"]')).toBeVisible();

      await openModule(page, 'nav-shipping', /\/app\/shipping$/);
      await expect(page.locator('[data-target="shipping-page"]')).toBeVisible();
    });

    if (orderPage.items.length > 0) {
      await test.step('Orders detail embeds OrderStockPanel and OrderDeliveriesPanel', async () => {
        await openModule(page, 'nav-orders', /\/app\/orders$/);
        await expect(page.locator('[data-target="orders-table"]')).toBeVisible();
        await page.locator('[data-target^="order-row-"]').first().click();
        await expect(page.locator('[data-target="order-stock-panel"]')).toBeVisible();
        await expect(page.locator('[data-target="order-deliveries-panel"]')).toBeVisible();
      });
    }

    errors.assertClean();
  });

  test('price lists directory + editor and finance customer billing / rebates / settings', async ({
    page,
  }) => {
    const errors = attachErrorCollector(page);
    const suffix = Date.now().toString(36).toUpperCase();
    const plCode = `E2E-${suffix.slice(-5)}`;

    await signInAsAdmin(page);

    await test.step('Create price list and inspect editor tabs', async () => {
      await openModule(page, 'nav-price-lists', /\/app\/price-lists$/);
      await expect(page.locator('[data-target="price-lists-page"]')).toBeVisible();
      await page.locator('[data-target="pl-create"]').click();
      await page.locator('[data-target="pl-code"]').fill(plCode);
      await page.locator('[data-target="pl-name"]').fill(unique('Price List'));
      await page.locator('[data-target="pl-modal-submit"]').click();

      await expect(page).toHaveURL(/\/app\/price-lists\//);
      await expect(page.locator('[data-target="price-list-editor-page"]')).toBeVisible();
      await expect(page.locator('[data-target="pl-groups-card"]')).toBeVisible();

      await page.locator('[data-target="pl-editor-segments-zones"]').click();
      await expect(page.locator('[data-target="pl-zones-panel"]')).toBeVisible();

      await page.locator('[data-target="pl-editor-segments-exports"]').click();
      await expect(page.locator('[data-target="pl-export-plan-card"]')).toBeVisible();
    });

    await test.step('Finance tolerances, customer billing, and annual rebates', async () => {
      await openModule(page, 'nav-finance', /\/app\/finance$/);
      await expect(page.locator('[data-target="finance-page"]')).toBeVisible();
      await expect(page.locator('[data-target="finance-segments"]')).toBeVisible();

      // Settings tab
      await page.locator('[data-target="finance-segments-settings"]').click();
      await expect(page.locator('[data-target="finance-settings-section"]')).toBeVisible();
      await page.locator('[data-target="finance-qty-tolerance-field"]').fill('2');
      await page.locator('[data-target="finance-price-tolerance-field"]').fill('1.5');
      await page.locator('[data-target="finance-settings-save"]').click();
      await expect(page.locator('[data-target="finance-settings-notice"]')).toContainText('Saved');

      // Customer Invoices tab
      await page.locator('[data-target="finance-segments-customer-invoices"]').click();
      await expect(page.locator('[data-target="customer-billing-section"]')).toBeVisible();
      await page.locator('[data-target="customer-billing-legacy-btn"]').click();
      await expect(page.locator('[data-target="customer-billing-legacy-modal"]')).toBeVisible();
      await page.locator('[data-target="customer-billing-legacy-modal-close"]').click();

      // Annual Rebates tab
      await page.locator('[data-target="finance-segments-customer-rebates"]').click();
      await expect(page.locator('[data-target="customer-rebates-section"]')).toBeVisible();
      const scheduleName = unique('Gold Rebate');
      await page.locator('[data-target="rebate-new-schedule-btn"]').click();
      await expect(page.locator('[data-target="rebate-schedule-modal"]')).toBeVisible();
      await page.locator('[data-target="rebate-schedule-name"]').fill(scheduleName);
      await page.locator('[data-target="rebate-schedule-submit"]').click();
      await expect(page.locator('[data-target="rebate-schedules-table"]')).toContainText(
        scheduleName,
      );
    });

    errors.assertClean();
  });
});
