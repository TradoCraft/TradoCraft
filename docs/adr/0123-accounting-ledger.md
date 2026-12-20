# 0123 — Accounting ledger in TradoCraft

**Status:** Accepted (decision only; built in phases L1b to L8 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md)).
Supersedes [ADR 0008](0008-accounting-stays-external.md). Accepts the money and finance part of
[ADR 0007](0007-ledgers.md). Changes [ADR 0019](0019-inventory-stock-ledger.md) (valuation),
[ADR 0046](0046-supplier-invoices-and-three-way-match.md) (the `paid` status) and
[ADR 0097](0097-customer-billing-and-rebates.md) (no ledger).

**Context.** ADR 0008 kept the general ledger, VAT returns and annual accounts in an external
accounting package until the operational ERP was proven. The finance crate was built as a register
around that boundary: customer invoices and credit notes are posted documents (ADR 0097), supplier
invoices are matched and approved and then marked paid by hand (ADR 0046), and stock moves carry a
cost but nothing values the stock (ADR 0019). There are no journals, no chart of accounts, no
receivables or payables balances, no payments, no bank statements, no fixed assets, no budgets and
no financial reports. The open-source ERPs TradoCraft is measured against all have them, and
TradoCraft is self-hosted by companies in many countries, most of which have no external package
wired to it. ADR 0007 proposed a money ledger with the same rules as the stock ledger but left it
*Proposed*.

## Decision

1. **TradoCraft keeps a double-entry general ledger, with two modes per company.**
   `accounting.settings.mode` is:
   * `export` (the default, also for existing companies): the ledger is kept in full, and posted
     journal entries are also exported to the external accounting package (CSV and a generic
     accounting XML, remembering what was exported). The two run side by side until the ledger is
     trusted. This is the export that ADR 0019 and the roadmap listed as later work.
   * `book_of_record`: TradoCraft is the statutory ledger. VAT returns, listings and annual
     accounts come from localisation packs (phase L8).

   Switching a company from `export` to `book_of_record` is an audited administrator action.
   **Peppol stays with a certified access point** (as in ADR 0008): TradoCraft stores status and
   history, it does not operate Peppol infrastructure.

2. **A new crate and schema: `tradocraft-accounting` / `accounting`, module `accounting`.** It owns
   the chart of accounts, fiscal years and periods, journals, entries and lines, analytic
   dimensions, balances, exchange rates, reconciliations, payments, bank statements, fixed assets,
   budgets and report layouts. The `finance` crate keeps the documents (customer invoices, credit
   notes, supplier invoices) and posts them through the public accounting API. **Dependencies go one
   way:** finance, inventory, purchasing, delivery and production call accounting; accounting never
   reads their tables. Permissions `accounting.read`, `accounting.write` (draft entries),
   `accounting.post`, `accounting.admin` (chart, periods, journals, mappings) and a new role
   `accountant`.

3. **Ledger rules (the stock-ledger patterns, applied to money).**
   * **Immutable posted entries.** An entry is `draft`, then `posted`; posted entries and their lines
     cannot be changed or deleted (trigger, as on `inventory.stock_moves`). Corrections are reversal
     entries.
   * **Balanced.** Debits equal credits per entry, checked by a deferred constraint trigger at
     posting and by property tests. A line has a debit or a credit in company currency, never both,
     plus the amount in the document currency and the rate. Money follows ADR 0002 (`numeric`,
     `rust_decimal`, strings in JSON).
   * **Posted with the source.** An entry generated from a document is written in the same
     transaction as the document or stock move it comes from: both commit or neither does.
   * **Idempotent source link.** Entries carry `(source_type, source_id, purpose)`, unique per
     company. Posting the same source twice returns the existing entry. A backfill of documents
     made before the ledger uses the same link.
   * **Gapless numbering per journal and year** through `core::numbering`.
   * **Fiscal periods with a lock date.** Monthly periods are `open`, `closed` or `locked`, and a
     company has a lock date. Posting into a closed or locked period, or before the lock date, is
     refused (409). Reopening a closed period is an audited accountant action.
   * **No suspense account.** Postings use default accounts per company, overridden per product
     category and product, and VAT rates mapped to accounts and tax grids. A missing mapping blocks
     the posting with a 422 that names what is missing; the source document is not saved either.
   * **Projections.** Account and analytic balances are written in the same transaction and can be
     rebuilt and checked from the lines, like the stock balances.
   * Everything is scoped by `company_id` (ADR 0003) and configuration changes and corrections are
     audited.

4. **Perpetual stock accounting at weighted average cost from the start.** Every stock move with a
   value is posted to the ledger. The inventory crate keeps **one weighted average cost per company
   and product** (not per warehouse), updated in the same transaction as each move in ledger order
   (phase L1b, before the ledger itself). Receipts with a cost add quantity and value; issues,
   consumption, scrap and shipments are booked at the current average. Transfers inside a company
   do not change it; a reversal still copies the cost of the move it reverses (ADR 0019).
   **A reversal never changes the average.** The reversal is booked unchanged at its original
   cost, and a **cost adjustment** in the same transaction sets the remaining value to the remaining
   quantity × the average before the reversal; the difference goes to the price difference account.
   This keeps the value at zero when no quantity is left and never lets it go negative. Examples:
   1 unit received at 100 and 1 at 0 (average 50), 1 issued at 50, the receipt at 0 reversed: 0 units
   and a value of 50 remain, and the adjustment takes the 50 out of stock. 10 received at 100 and
   10 at 0 (average 50), 5 issued at 50, the receipt at 100 reversed: 5 units and a value of -250
   remain, and the adjustment brings the value to 250 (5 × 50). The same adjustment clears any value
   left (rounding) whenever the quantity reaches zero.
   Cost adjustments are **inventory records** (`inventory.cost_adjustments`, linked to the move that
   caused them, in ledger order), so L1b can store and replay them before the ledger exists. Once
   L2 is active, each adjustment is posted to the ledger in the same transaction (stock against price
   difference, source `cost_adjustment`); adjustments made before L2 are posted by L2's backfill
   through the same idempotent source link. A late
   move uses the average at the time it is posted (no back-dated recalculation). Supplier price
   differences revalue the share still in stock; the rest goes to a price difference account.
   **Standard cost is no longer used for valuation**; it stays for quotations, cost roll-ups and
   as the default cost of opening balances. FIFO may be added later as an option per product
   category, only if a user needs it.

5. **Several analytic dimensions from day one.** Every company starts with `cost_centre`, `project`
   and `division`, and can add its own dimensions. A journal line has **at most one value per
   dimension**. A dimension can be required per account (or account kind), for example a cost
   centre on every expense line. Values are suggested from the source document (the production
   division of a production order, the project of an order or job, the default cost centre of the
   user or warehouse). Budgets and reports filter and group by any dimension without schema
   changes.

6. **Country-neutral core, localisation packs for the rest.** The ledger code knows no country.
   Charts of accounts, tax grids, report layouts (profit and loss, balance sheet, VAT report as data:
   lines made of account ranges and tags) and statutory exports come as **localisation packs**,
   loaded like integrator packs ([ADR 0114](0114-integrator-packs.md)) and applied by company
   bootstrap ([ADR 0047](0047-company-bootstrap.md)). A generic pack is the default; **Belgium is the
   first country pack** (minimum standard chart of accounts, VAT grids, CODA, and in L8 the VAT
   return, client listing, intra-EU listing and annual accounts).

7. **Supplier invoice payment comes from reconciliation.** The supplier invoice status `paid`,
   `paid_at`, `payment_reference` and the `mark-paid` action of ADR 0046 are removed. Whether an
   invoice is open, partly paid or paid is derived from the residual amount of its payable line
   after reconciliation with payments (phase L3); customer invoices get the same derived state.
   This is a **breaking change** of the API and data. It is acceptable because there are no live
   installations; the phase that removes it lists it as **Breaking** in the CHANGELOG.

8. **Out of scope:** payroll, consolidation, intercompany flows (ADR 0003 still applies),
   e-commerce, operating Peppol.

Table and column specifics are sketched in the plan; each phase ADR fixes them.

## Consequences

* ADR 0008 is superseded. The statement "statutory accounting stays in the accounting package"
  disappears from the README and the roadmap. In `export` mode, the default, the external package
  stays the statutory ledger, but TradoCraft still changes for those companies: the ledger is kept
  and exported, and L3 removes `mark-paid` and the supplier invoice `paid` status for every
  company (decision 7).
* ADR 0007 is accepted in full: stock through ADR 0019, money through this ADR.
* ADR 0019 changes in L1b: "valuation stays out of scope" and the standard-cost fallback for
  `unit_cost` no longer hold.
* ADR 0046 changes in L3 (no `paid` status, supplier credit notes added). ADR 0097's "no ledger,
  no receivables balance, no payment status" no longer holds once L2 and L3 land; its rebate
  opening balances stay as they are.
* Posting in the source transaction means a missing account mapping stops an invoice, a receipt or
  a shipment. Company bootstrap and the localisation pack must therefore leave a company fully
  mapped, and the error must say exactly which mapping to add.
* Every move with a value now changes the product's average cost, so inventory, purchasing,
  delivery and production tests gain cost assertions, and the average-cost projection is checked
  against a replay of the ledger.
* A new module touches the shared files listed in the roadmap (`crates/core/src/modules.rs`,
  `crates/core/src/auth.rs`, `apps/api/src/lib.rs`, OpenAPI, the Dart client and translations).
