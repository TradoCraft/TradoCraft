# Qodo review: crates/sales + crates/finance + crates/pricing

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `crates/sales`, `crates/finance`, `crates/pricing`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Order PDFs can go to the wrong contact

- Level: action_required · Correctness
- Location: `crates/sales/src/orders.rs:1175-1175`
- Status: fixed (7ac8944)

`recipient` picks a ticket matching either the order or its quotation and sorts by `(t.order_id = $2) DESC`. For a ticket linked only to the quotation, `order_id` is NULL, and PostgreSQL sorts NULL first under `DESC`, so the quotation ticket wins over a ticket linked directly to the order. Sending (`orders.rs:1362-1367`) then mails that contact and writes it to `sales.orders.contact_id`, which also decides portal visibility for the `own` scope. Sorting with `NULLS LAST` or `COALESCE(t.order_id = $2, false) DESC` fixes it.

Resolution: the recipient query now sorts with `(t.order_id = $2) DESC NULLS LAST`, so a ticket on the order wins over a newer one on its quotation. Test: `a_ticket_on_the_order_wins_over_a_newer_one_on_its_quotation` (`apps/api/tests/orders.rs`).

### Former recipients can act on orders

- Level: action_required · Security
- Location: `crates/sales/src/order_portal.rs:162-163`
- Status: fixed (7ac8944)

Both portal mutations check visibility with `load` before the order row is locked. For confirmation the race is closed: `confirm_order` locks and refuses any revision other than the current one (`orders.rs:1490-1502`), and `order_portal::confirm` reloads through `get`, which re-applies the visibility filter after the lock and returns 404, rolling back the transaction (`order_portal.rs:152`, `crates/portal/src/lib.rs:676-685`). `request_priority` has no such recheck: `order_priority::create_request` locks the order (`order_priority.rs:101-105`) but does not check the contact again, so a contact who loses access because staff sent a new revision to someone else at the same moment can still file a priority request. The window is short and the result is a request staff review, but it is a real check-then-act gap.

Resolution: `order_portal::request_priority` now locks the order row (`FOR UPDATE`) before the visibility check, so a revision sent to another contact at the same moment either commits first and the check returns 404, or waits for the request. Test: `a_contact_who_loses_the_order_while_requesting_a_priority_is_refused` holds the order in a staff transaction while the portal request runs.

### Order PDFs show negative discounts

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/order_doc.rs:143-144`
- Status: fixed (e5b3adc)

The order confirmation prints the list price and a combined discount `100 - factor` for every discountable line. With a negative rebate (a surcharge) the factor is above 100, so the PDF shows a negative discount next to the lower list price. The quotation PDF treats this case separately and prints only the resulting net price (`crates/sales/src/pdf.rs:134-151`), so the same line looks different on the quotation and on the order.

Resolution: `order_doc` now uses the quotation PDF's rule: for a surcharge (negative rebate, or a combined factor above 100) the line shows only the net unit price and no discount. Unit tests in `crates/sales/src/order_doc.rs`.

### Huge quantities crash the request thread

- Level: remediation_recommended · Reliability
- Location: `crates/pricing/src/lib.rs:116-116`
- Status: fixed (67148ad)

`price_line` multiplies the net unit price by the quantity with plain `Decimal` `*`, which panics on overflow, and only checks that the quantity is positive. Callers do not bound the quantity or a price entered for a price-on-request product (`crates/sales/src/service.rs:343-391`, `crates/sales/src/orders.rs:921-928`), so a large enough JSON value panics before the `numeric(18,4)` column could refuse it. There is no `panic = "abort"` profile, so the server keeps running, but the request ends in a dropped connection instead of a 422. `totals` (`lib.rs:138-159`) has the same unchecked sums.

Resolution: `price_line` refuses a quantity or list price beyond the `numeric(18,4)` columns, a line total beyond `numeric(18,2)` and a VAT rate above 100 % (`PricingError::AmountTooLarge` / `InvalidVatRate`, mapped to 422 by every caller). Within these bounds the multiplication and the sums in `totals` stay far inside the `Decimal` range, so `totals` keeps its signature. Entering a freight amount beyond the line total column is refused as well (39c372c). Tests: `huge_quantities_and_prices_are_refused_not_overflowed` (pricing crate) and `out_of_range_quantities_prices_and_rounding_steps_are_refused` (`apps/api/tests/pricing.rs`).

### Quotes reuse freight after edits

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/shipping.rs:142-145`
- Status: fixed (39c372c)

`shipping::sync` keeps a `quoted` request and its amount as long as some line still needs a carrier quote. For changed quantities this is a documented, deliberate simplification (`docs/adr/0026-shipping-workflow-and-purpose.md:36-38`). A change of `delivery_country_code` is not covered by that decision: the old freight price stays on the quotation and passes the send check, although it was quoted for a different destination.

Resolution: a shipping request now records the delivery country it was quoted for (`quoted_country_code`, migration `20270320000001_shipping_quote_country.sql`). When `shipping::sync` finds a quoted request for another country than the saved draft's, it cancels it (kept as history, audited with reason `delivery_country_changed`), removes the `SHIPPING` line and opens a new request for logistics. Changed quantities still keep the quote, as ADR 0026 decides; the ADR now describes the country rule. Test: `a_new_delivery_country_reopens_a_quoted_request` (`apps/api/tests/shipping.rs`).

### Large supplier invoice lines can panic

- Level: informational · Reliability
- Location: `crates/finance/src/invoices.rs:390-391`
- Status: fixed (90b7c8c)

`validate_lines` checks `quantity * unit_price` and `net * vat_rate` with `checked_mul`, but caps neither the quantity nor the price, only their scale (`invoices.rs:322`). `insert_lines` then adds `l.net + l.vat` and the running net and VAT totals with plain `+`, which panics if the sum leaves the `Decimal` range. The input needed is absurd, but it bypasses the existing "amount too large" error and ends the request with a panic.

Resolution: `validate_lines` now refuses a quantity or unit price beyond the `numeric(15,4)` columns and a line gross beyond `numeric(15,2)` (checked addition), and `insert_lines` refuses an invoice total beyond the column, all as 422. Test: new cases in `invoice_number_is_unique_per_supplier_and_input_is_validated` (`apps/api/tests/finance.rs`).

### Fine price increments round incorrectly

- Level: informational · Correctness
- Location: `crates/pricing/src/lib.rs:326-326`
- Status: fixed (67148ad)

`change_price` rounds to the chosen step and then rounds the result again to 4 decimals. The bulk price change accepts any step above 0 and up to 100 with no limit on decimals (`crates/products/src/bulk.rs:101-106`), so a step like `0.00003` gives results that are not multiples of it (`0.00006` becomes `0.0001`). Refusing steps with more than 4 decimals would match the stored precision.

Resolution: the bulk price change refuses rounding steps with more than 4 decimals (the stored precision), so every result is a multiple of the step and the final `round_dp(4)` no longer changes it. Test: `out_of_range_quantities_prices_and_rounding_steps_are_refused`.

### Sent imports lack a send date

- Level: informational · Correctness
- Location: `crates/sales/src/quotation_import.rs:418-421`
- Status: dismissed (by design, ADR 0067)

An imported quotation with status `sent` gets its status set but `sent_at` stays NULL; the normal send sets it (`crates/sales/src/routes.rs:743`). The import file has no send date (`quotation_import.rs:50-59`), so `now()` would not be accurate either, but reports that filter or show `sent_at` (`crates/reports/src/catalog.rs:128`) treat these quotations as never sent. Using the quote date, or documenting the gap, would settle it.

Resolution: ADR 0067 already decided that an imported `sent` quotation keeps the original sent date unspecified, and `open_quotations_are_searchable_convertible_and_retryable` asserts it. Neither the import time nor the quote date is the date the offer was really issued, so storing one would make reports wrong in another way. The ADR now states the consequence: reports that filter or show the sent date leave these quotations out, and they are selected by status (f5fa8b9).

### Staff can copy other customers' data

- Level: action_required · Security
- Location: `crates/finance/src/billing.rs:1309-1309`
- Status: dismissed (customers are shared master data by design)

Customers have no `company_id` on purpose: `crm.customers` is master data shared by all companies of the installation, with per-company terms in separate tables (`docs/adr/0003-multi-company.md:12-14`, `migrations/20261105000002_crm.sql:1-2`). Looking a customer up globally in `register_legacy_invoice`, the open-order import and the rebate handlers is therefore the intended model, and every record created there carries the acting company's `company_id`. The reviewer did not have the ADR or the migration in the partial tree.

### Approved rebates show revised sales

- Level: remediation_recommended · Correctness
- Location: `crates/finance/src/customer_rebates.rs:548-551`
- Status: dismissed (documented behaviour)

An approved rate is stored with the eligible sales it was based on so it survives later changes to the inputs, and the review then returns the stored `approved_rate` next to the current calculation, with no re-approval. This is written down as the decision in `docs/adr/0097-customer-billing-and-rebates.md:104-115`, and `approve_rate` stores the figures at `customer_rebates.rs:736-747`. Editing an opening balance afterwards changes the shown proposal, not the approved rate, as intended.

### Freight quotes bypass carrier outreach

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/shipping.rs:512-515`
- Status: dismissed (the send check needs a price entered by logistics, not a recorded outreach)

The workflow requirement is that a person sets the freight price before the customer sees the quotation (`docs/adr/0026-shipping-workflow-and-purpose.md:5-6`). Entering a quote needs `shipping.manage` (`shipping.rs:506`), records `quoted_by` and `quoted_at`, and is audited (`shipping.rs:549`). The `requested` step is a progress marker for logistics; skipping it when the price is already known does not let an unpriced quotation through.

### Freight retries overwrite outreach

- Level: remediation_recommended · Correctness
- Location: `crates/sales/src/shipping.rs:461-461`
- Status: fixed (39c372c)

Accepting `requested` as well as `open` is explicit at `shipping.rs:461`, so logistics can record that they asked another carrier. But the call overwrites the row's `carrier`, `notes`, `requested_at` and `requested_by` (`shipping.rs:467-475`), and its audit entry records only the carrier (`shipping.rs:477-485`). The notes of an earlier request, such as the price or delivery terms a carrier gave, are therefore lost when logistics asks the next carrier, and the audit log cannot bring them back. Recording the notes in the audit entry, or keeping one row per outreach, would preserve them.

Resolution: the `requested` audit entry now records the notes as well as the carrier. Each outreach is therefore kept in the audit log with its carrier, notes, user and time, while the row shows the latest one; a row per outreach was not needed for that. Test: `a_new_delivery_country_reopens_a_quoted_request` checks the two audit entries of a retry.

### Order product sets repeat products

- Level: informational · Correctness
- Location: `crates/sales/src/cooccurrence.rs:14-14`
- Status: dismissed (deduplicated by the consumer)

The query can return the same product more than once per order, but `count_pairs` turns each order's list into a `BTreeSet` before counting (`crates/products/src/relations.rs:439-440`). Repeated lines therefore do not inflate the single or pair counts.
