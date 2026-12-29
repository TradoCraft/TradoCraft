# Accounting ledger and warehouse management: implementation plan

> **For implementers:** one phase per worktree and pull request from `origin/main`. Every phase starts
> with its ADR, then the migration, the crate code with tests, the OpenAPI update and the Flutter screens.
> Leptos screens follow under the parity plan. Verify with the commands under *Verification* in the
> [ROADMAP](../../ROADMAP.md). Build with `CARGO_BUILD_JOBS=2` and one building agent at a time.

**Goal:** close the two biggest functional gaps against the broad open-source ERPs:

1. **Accounting:** a double-entry general ledger, receivables and payables with payments and
   reconciliation, fixed assets, budgets and financial reports.
2. **Warehouse management:** barcodes and scanning, put-away, pick/pack/ship execution, planned
   cycle counts, and lot quality and traceability.

---

## 0. Starting point

### Warehouse: already in place (ADR 0019, 0035)

| Capability | State |
|---|---|
| Multiple warehouses and service vans | Done (`inventory.warehouses`, kind `warehouse` or `van`) |
| Bins | Done: `inventory.locations` inside a warehouse. They have no type, capacity or walking order yet |
| Lots | Done, with expiry dates and FEFO reservations. Expired lots are excluded |
| Serial numbers | Done, with as-built genealogy (ADR 0011) and one move per unit |
| Stock ledger | Immutable double-entry moves, balance projection, reversals, client-chosen ids |
| Counts and adjustments | Done: a count snapshots expected stock, then posts the differences. Serial products are not counted |
| Transfers | Done for one step. The `transit` virtual location exists but no two-step flow uses it |
| Picking | A delivery note proposes picks from reservations, one note at a time, on paper or on screen |
| Barcodes | One `products.barcode` field only: no scanning in the app, no location, lot or serial labels |
| Valuation | Cost per move (the paid price or the standard cost). No FIFO or average cost |

### Accounting: already in place (ADR 0008, 0046, 0097)

| Capability | State |
|---|---|
| Customer invoices and credit notes | Done: drafted from shipped delivery notes, posted with numbers, VAT regimes, PDF |
| Supplier invoices | A register with three-way matching, approval, disputes and a `paid` status with a date and reference |
| Money | `numeric`, 2 decimals on documents and 4 on costs, `rust_decimal`, strings in JSON (ADR 0002) |
| Ledger | **None.** ADR 0007 proposed the money ledger but it is still *Proposed*. ADR 0008 keeps the GL, VAT returns and annual accounts in the external package |
| Payments, bank statements, chart of accounts, fiscal periods, assets, budgets | None |

**Consequence:** the warehouse work extends a solid base. Accounting is a new subsystem, and it
first needs a decision that changes ADR 0008.

---

## 1. Decision first (phase L0, small)

**ADR "Accounting ledger in TradoCraft", which supersedes ADR 0008 and completes the money part of ADR 0007.**

Recommendation: build a real, statutory-grade double-entry ledger and give each company the setting
`accounting.settings.mode`:

* `export` (default for existing companies): the ledger is kept, and posted journal entries are also
  exported to the external accounting package. The two run side by side until the ledger is trusted.
  This is the export that ADR 0019 and the ROADMAP list as "later".
* `book_of_record`: TradoCraft is the ledger. VAT returns and annual accounts come from
  localisation packs (phase L8).

Because TradoCraft is self-hosted worldwide, the core ledger stays country-neutral. Charts of
accounts, tax grids and statutory reports come as **localisation packs** loaded like integrator packs
(ADR 0114). Belgium (the minimum standard chart of accounts and VAT grids) is the first pack, and a
generic pack is the default.

The ADR also settles:

* **A new crate and schema** `tradocraft-accounting` / `accounting`. The `finance` crate keeps the
  documents (invoices, credit notes, supplier invoices) and posts to the ledger through the
  accounting API. The dependency goes one way: finance, inventory, purchasing and production call
  accounting.
* **Perpetual stock accounting at weighted average cost from the start** (decided). Every stock
  move with a value creates a ledger entry at the product's average cost (phase L1b). Standard
  cost stays for quotations and cost roll-ups, not for valuation. FIFO is a possible later option
  (L7).
* **Several analytic dimensions from day one** (decided): cost centre, project and division, plus
  dimensions a company adds. Entry lines carry one value per dimension, so budgets (L5) and reports
  need no schema change later.
* **Removing the supplier invoice `paid` status.** Payment becomes derived from reconciliation
  (there are no live installs, so a breaking change is acceptable; note it in the CHANGELOG).
* **Out of scope:** payroll, consolidation, e-commerce, and running Peppol ourselves (it stays
  with an access point).

---

## 2. Accounting phases

### L1 General ledger core (large)

* **Chart of accounts** (`accounting.accounts`): `code` unique per company, `name` (translatable),
  `kind` (`asset | liability | equity | income | expense`), `subkind` (`receivable`, `payable`, `bank`,
  `stock`, `vat`, `fixed_asset`, ...), `reconcilable`, `active`, `parent_id` for grouping. Templates
  come from the localisation pack and are applied by company bootstrap (ADR 0047).
* **Fiscal years and periods** (`fiscal_years`, `fiscal_periods`): monthly periods with the status
  `open | closed | locked`, plus a company lock date. Posting into a closed period is a 409, and an
  accountant can reopen one (audited).
* **Journals:** `sales`, `purchase`, `bank`, `cash`, `stock`, `general`, `opening`, `closing`. Each
  journal numbers its entries per year without gaps (`core::numbering`).
* **Entries and lines** (`journal_entries`, `journal_lines`): an entry is `draft`, then `posted`, and
  posted entries are immutable (trigger, as on `stock_moves`). Corrections are reversal entries.
  Each line has the account, a debit or a credit (`numeric(18,2)` in company currency, never both),
  `amount_currency` and `currency`, the rate, an optional partner, the tax and its tax grid tags,
  and a due date.
* **Analytic dimensions** (`analytic_dimensions`, `analytic_accounts`, `journal_line_analytics`):
  seeded with `cost_centre`, `project` and `division`; a company can add more. A line has at most
  one value per dimension. Per account (or account kind) a dimension can be required, so for
  example every expense line needs a cost centre. Values are suggested from the source: the
  production division of a production order (ADR 0049) for `division`, the project set on a sales
  order, purchase order or field-service job for `project`, and the user's or warehouse's default
  cost centre.
* **Balance invariant:** a deferred constraint trigger checks that debits equal credits per entry
  when posting, plus property tests that post random entries.
* **Idempotent source link:** a unique `(source_type, source_id, purpose)` on entries, so posting a
  document twice returns the existing entry, the same pattern as stock moves.
* **Projection:** `account_balances` per company, account, period and partner, plus
  `analytic_balances` per account, period and dimension value, written in the same transaction. It has `rebuild` and `check` like the stock balances.
* **Exchange rates** (`exchange_rates`): delivered by L1b (manual entry plus an optional worker
  job that imports daily rates); L1 uses them for document currencies. Revaluation of open items in foreign currency is in L3.
* **Permissions:** `accounting.read`, `accounting.write` (draft entries), `accounting.post`,
  `accounting.admin` (chart, periods, journals) and a new role `accountant`. Everything is scoped
  by `company_id` and audited.
* **Screens:** chart of accounts, journals, a manual entry editor (keyboard-first, balance shown
  live), account ledger with drill-down to the source document.

### L1b Average cost in inventory (medium, can run before or alongside L1)

* `inventory.product_costs (company_id, product_id, quantity, value, average_cost)`, updated in the
  same transaction as every move, in ledger order (`seq`), with the row locked like the balances.
* A receipt with a cost (purchase receipt, production output, a return at its original cost) adds
  quantity and value and recomputes the average. A cost in another currency is converted to
  company currency first, at the rate on the receipt date from `exchange_rates` (L1), or at the
  purchase order's fixed rate where it has one; the average is only ever computed from company
  currency values. L1b therefore delivers the `exchange_rates` table (manual entry plus the
  optional worker import) itself, and L1 reuses it, so foreign-currency receipts that purchasing
  accepts today keep working without mixing currencies. A receipt with no rate for its date is
  refused (422) and names the missing rate. Every issue, scrap and consumption is booked at
  the current average, which replaces the standard-cost fallback for `unit_cost` on moves.
* Transfers inside the company don't change the average (one average per company, not per
  warehouse). Reversals still copy the cost of the original move, as ADR 0019 requires, but never
  change the average: a cost adjustment in the same transaction sets the remaining value to the
  remaining quantity × the average before the reversal (zero when no quantity is left, never
  negative), and clears rounding residue whenever the quantity reaches zero (ADR 0123, decision 4).
* `inventory.cost_adjustments (company_id, product_id, move_id, seq, amount, reason)`: append-only,
  in ledger order, replayed by `rebuild` with the moves. They need no ledger; L2 posts each one
  (stock against price difference) in the same transaction once it is active, and its backfill
  posts those made earlier.
* Stock found by an adjustment or count enters at the current average; opening balances take a
  cost from the import, defaulting to the standard cost.
* Production output is valued at the average cost of the components it consumed plus operation
  costs where work centres have rates (ADR 0063).
* A supplier invoice price that differs from the receipt revalues the average for the share still
  in stock; the share already issued goes to a price difference account (posted in L2).
* No back-dated recalculation: a move posted late uses the average at the time it is posted. A
  `rebuild` replays the ledger to check the projection, like the stock balances.
* A stock valuation report at a date (quantity × average from the ledger), reconciled with the
  stock account once L2 posts.
* Update ADR 0019 ("valuation stays out of scope" no longer holds).

### L2 Automatic posting from existing documents (large)

Mapping configuration: default accounts per company, overridden per product category and per
product, and VAT rates mapped to accounts and tax grids. A missing mapping blocks posting with a
422 that names what is missing. Nothing silently goes to a suspense account.

| Event (module) | Entry |
|---|---|
| Customer invoice posted (finance) | Debit receivable, credit revenue and VAT payable |
| Credit note posted (finance) | The reverse of the above |
| Goods receipt (purchasing → inventory) | Debit stock, credit goods received not invoiced (GRNI) |
| Supplier invoice approved (finance) | Debit GRNI and VAT receivable, credit payable. A price difference goes to stock for the share still on hand and to the price difference account for the rest (L1b). Expense lines without a receipt go straight to expense |
| Shipment (delivery) | Debit cost of goods sold, credit stock |
| Production consumption and output (production) | Stock to work in progress at average cost, then WIP to finished goods at the output value |
| Adjustment, count, scrap (inventory) | Stock against inventory differences or scrap expense |
| Repair or field-service parts use | Stock against service cost of sales (or the analytic job) |
| Stock move reversal | A reversal of the linked entry |
| Cost adjustment (inventory, L1b) | Stock against the price difference account |

* Posting runs in the same transaction as the source document, so the source and its entry
  commit together or not at all.
* A backfill command posts entries for documents that existed before the ledger, including L1b's
  cost adjustments. It is idempotent through the source link.
* **Export** (mode `export`): a journal export as CSV and a generic accounting XML, filtered by
  period and journal, which remembers what was already exported. A connector for the existing
  accounting package's API follows if needed.

### L3 Receivables, payables, payments and bank (large)

* **Open items:** the receivable and payable lines, with a residual amount kept from
  reconciliations.
* **Reconciliation** (`reconciliations`, `reconciliation_lines`): partial and full matches, an
  exchange difference entry when rates differ, and unreconcile (audited).
* **Payments:** register a customer receipt or supplier payment (bank or cash journal) and
  reconcile it with invoices in one step. Early-payment discounts are allowed.
* **Bank statements:** import CAMT.053, and CODA through the Belgian pack. Statement lines are
  matched by structured reference (OGM/VCS printed on invoices), amount and partner, then the user
  confirms the suggestions.
* **Supplier payment runs:** select approved invoices due by a date, then export a SEPA credit
  transfer (pain.001) file.
* **Reports and documents:** aged receivables and aged payables (by due date, buckets configurable),
  customer statements as a Typst PDF and by mail. A credit limit warning on orders can follow.
* Supplier invoice "paid" and customer invoice "open/paid" are shown from the residual amounts.
* **Supplier credit notes** (out of scope in ADR 0046) are added here, since payables need them.

### L4 Fixed assets (medium)

> **Status:** built ([ADR 0143](../../adr/0143-fixed-assets-and-depreciation.md),
> [ADR 0145](../../adr/0145-disposal-of-fixed-assets.md)), without the disposal of a part of an asset.

* **Asset categories:** asset, depreciation and expense accounts, method, useful life.
* **Assets:** created by hand or from a supplier invoice line. Each has a value, salvage value,
  start date and analytic values (cost centre, project, division).
* **Methods:** straight-line and declining balance (with a switch to straight-line), prorated
  from the start date (daily or monthly).
* **Schedule:** generated per period and recalculated when changed. Already posted lines stay
  unchanged.
* **Monthly depreciation run:** a worker job (ADR 0052) or a manual run, one entry per asset and
  period, idempotent through the source link.
* **Disposal and sale:** depreciation up to the date, then the gain or loss posted. Partial
  disposal follows later.
* **Reports:** asset register and a depreciation table per year.

### L5 Budgets (medium)

> **Status:** built. First part ([ADR 0146](../../adr/0146-budgets.md)): budgets, entry, import and budget against actual.
> Second part ([ADR 0147](../../adr/0147-analytics-on-orders-and-invoices.md)): cost centre and project on purchase orders and
> supplier invoices, orders against the budget and the warning on orders.

* **Budgets:** versions per fiscal year (`draft | approved`). Lines per account and period,
  optionally per value of one or more dimensions (a budget per cost centre, per project, or per
  division and cost centre).
* **Entry:** imported with the existing import framework (ADR 0067), or entered as a yearly amount
  that is spread over the periods.
* **Budget against actual:** per account and dimension value, with the variance and percentage,
  and drill-down to the entries. A project report shows budget, actual and committed (open purchase
  orders) per project.
* **Optional:** a warning when a purchase order would exceed the budget of its cost centre or project.

### L6 Financial reports (medium)

> **Status:** built. First part ([ADR 0141](../../adr/0141-financial-reports-and-layouts.md)): profit and loss account,
> balance sheet, layouts, VAT by grid, general ledger and journals, with PDF, CSV and XLSX. Second part
> ([ADR 0142](../../adr/0142-cash-flow-and-scheduled-financial-reports.md)): cash flow statement, scheduled mails and the
> ledger entries in the report builder.

* Trial balance, general ledger detail, journal report, profit and loss, balance sheet, and later
  a cash flow statement (indirect method).
* **Report layouts** are data (lines made of account ranges and tags) and come from the
  localisation pack. They can be compared across periods and years, filtered or grouped by any
  dimension and drilled down to entries and source documents.
* **VAT report by tax grid**, so it can be checked against the external package's return.
* Listed in the report builder (ADR 0042), so the reports can also be scheduled by mail (ADR 0065).
  They export as PDF, CSV and XLSX.

### L7 Landed costs, optional FIFO (medium)

Landed costs are built (ADR 0148). FIFO is not: nobody has asked for it.

* **Landed costs:** freight and duties from a supplier invoice spread over goods receipts by value,
  weight or quantity. They raise the average cost for the share still in stock (as price
  differences do in L1b).
* **FIFO** as an optional method per product category, with cost layers consumed by issues. Only if
  a user needs it: average cost is the default.

### L8 Period close and statutory localisation (large, only for `book_of_record`)

* **Year-end close:** income and expense balances moved to retained earnings, an opening entry for
  the new year, and the year locked. *Built (ADR 0149), without the opening entry: balances run on
  over the years, so it would count them twice.*
* **Belgian pack:** VAT return (Intervat XML) from the tax grids, the annual client listing, the
  intra-EU listing, and annual accounts (the National Bank's XBRL), last and optional.
* Other countries add their packs. Peppol stays with the access point (ADR 0008).

---

## 3. Warehouse phases

### WH1 Barcodes and scanning (medium, first: every other WH phase uses it)

* **Barcodes per product** (`inventory.product_barcodes`): several codes per product, optionally
  tied to a unit (the box barcode means 12 pcs through `product_uoms`). This replaces
  `products.barcode`.
* **Location codes and labels:** every location gets a scannable code, and labels print as Typst
  PDFs for locations, lots, serial units and products (label printer sizes).
* **GS1-128 / DataMatrix parsing** in `core`: application identifiers 01 (GTIN), 10 (lot), 17
  (expiry), 21 (serial), 37 (count) and 00 (SSCC), and EAN-13/UPC check digits on entry.
* **One resolve endpoint** `GET /inventory/scan?code=`: returns what the code is (product with a
  unit, location, lot, serial unit, delivery note, purchase order, goods receipt), scoped to the
  company.
* **Flutter, both kinds of hardware** (decided):
  * Phones and tablets: camera scanning with `mobile_scanner` on Android and iOS.
  * Dedicated scanners: a keyboard-wedge listener (USB and Bluetooth scanners on desktop and web,
    and Android handhelds set to keyboard output). For Android handhelds that deliver scans as
    broadcast intents (Zebra DataWedge, Honeywell and similar), a small platform channel passes the
    scan to the same stream, so a scan doesn't depend on which field has focus.
  * Every source feeds one `ScanService` stream; the screens never know where a scan came from.
  * Test on a phone and on at least one dedicated Android handheld before WH1 is done. A shared `ScanField` widget is used on
  receipts, transfers, counts and picking. It gives sound and vibration feedback, and a scan that
  doesn't fit the screen gives a clear error.

### WH2 Location types, put-away and two-step transfers (medium)

> Location types, limits and put-away are built: [ADR 0154](../../adr/0154-location-types-and-put-away.md).
> Two-step transfers are built: [ADR 0155](../../adr/0155-two-step-warehouse-transfers.md). Pick-face replenishment is built: [ADR 0156](../../adr/0156-pick-face-replenishment.md).

* **Location attributes:** `kind` (`receiving | storage | picking | packing | shipping | quarantine`),
  capacity (units or volume and weight), `pick_sequence` (walking order), and mixed products or
  lots allowed or not.
* **Put-away rules:** product or category, then preferred location or zone. Receipts land in a
  receiving location. Put-away tasks propose the target, and the operator confirms by scanning it.
* **Two-step transfers:** between warehouses through the `transit` location, with send and receive
  steps and a list of transfers in transit (deferred in ADR 0019).
* **Pick-face replenishment** inside a warehouse: min and max per picking location, with proposals
  to move stock from storage.

### WH3 Pick, pack and ship (large)

* **Pick lists** over several delivery notes (batch and wave picking), filtered by carrier, date and
  zone. Lines are sorted by `pick_sequence`. A pick list generates the picks the delivery notes
  already make (ADR 0035), so shipping logic stays where it is.
* **Scan to confirm:** location, then product, lot or serial, then quantity. A short pick records
  the reason and lets you re-allocate or back-order. The delivery note lines update from the
  confirmed picks.
* **Packing:** packages (`delivery.packages`) with type, weight, dimensions and an optional SSCC.
  Items are scanned into packages. Packing slips and package labels are Typst PDFs.
* **Ship:** ships the note as today. Carrier integration stays out of scope: the tracking number is
  entered or scanned.
* **Screens:** one picking flow for phones and dedicated handhelds (big touch targets, a camera
  button only where there is a camera, nothing that needs one) and a desktop wave planner.

### WH4 Planned cycle counts (medium)

> Classes and count planning are built: [ADR 0157](../../adr/0157-planned-cycle-counts.md).
> Blind counts, recounts and the accuracy report are built: [ADR 0158](../../adr/0158-blind-counts-and-accuracy.md).
> Serial verification counts are built: [ADR 0159](../../adr/0159-serial-counts.md).

* **ABC classification** per warehouse by consumption value over a period: quantity × the
  weighted average cost each issue was booked at (from the stock moves, see L1b), not the standard
  cost. WH4 therefore needs L1b. Issues recorded before L1b carry the standard-cost `unit_cost` of
  ADR 0019; L1b marks the moves it costs (`cost_method = 'average'`), and the classification values
  older issues at their recorded standard cost, keeps them apart in its report and shows the share
  of value they contribute, so they are never presented as average cost. Older issues with no cost
  at all (`unit_cost` is null because the product had no standard cost) are not counted as zero:
  the report lists them separately with their quantity as "cost unknown", they are left out of the
  value totals and class shares, and a product with such issues in the period is flagged so its
  class can be checked by hand. A worker job runs it. Each class has a count frequency (for example A monthly, B quarterly,
  C yearly).
* **Count planning:** a worker job creates counts on the existing `inventory.counts` table for the
  locations and products that are due, spread over working days.
* **Blind counting:** the counter does not see the expected quantity (only with `inventory.admin`).
  A difference above a tolerance (quantity or value) asks for a recount before posting.
* **Serial verification counts:** scan the units at a location, then the system reports units
  missing and found. Missing units are scrapped or moved after approval, closing the gap noted in
  ADR 0019.
* **Accuracy report:** count accuracy by class, location and counter.

### WH5 Lot quality and traceability (medium)

> The lot status and quarantine on arrival are built: [ADR 0160](../../adr/0160-lot-quality.md).
> So are the trace, [ADR 0161](../../adr/0161-trace.md), and the recall, [ADR 0162](../../adr/0162-recall.md).

* **Lot status:** `available | quarantine | blocked`. Quarantined and blocked stock counts in
  `on_hand`, but it can't be reserved or shipped, like expired stock. Receiving into quarantine is
  allowed per product or supplier.
* **Trace report forwards and backwards:** for a lot or serial number, which receipt and supplier
  it came from, which production orders consumed it, which finished lots or units contain it, and
  which customers received them. It is built from the stock moves and genealogy (ADR 0011).
* **Recall:** from a trace, the list of affected customers with a mail merge (ADR 0098).

---

## 4. Order and dependencies

```
L0 decision ─► L1b average cost ─► L1 ledger ─► L2 posting ─► L3 receivables/payables/bank ─► L6 reports ─► L4 assets ─► L5 budgets ─► L7 landed costs ─► L8 close/statutory
WH1 barcodes ─► WH3 pick/pack/ship ─► WH2 put-away/transit ─► WH4 cycle counts ─► WH5 lot quality
L1b average cost ─► WH4 cycle counts
```

* L1b (average cost) lives in the inventory crate and does not need the ledger, so it can go first:
  it changes what every move costs, and L2 must post those costs. L1b must also land before WH4,
  whose ABC classification uses the average cost of each issue. L1b brings the exchange rates that
  L1 later uses, so it does not depend on L1. Otherwise the two tracks are independent. Run one track at a time, or alternate PRs (one building agent at a time on this
  machine).
* **Suggested start:** L0 (the ADR, no code) and WH1 (visible, unlocks scanning). Then L1b, L1
  and L2, which carry the most design risk, so they should be reviewed early.
* Rough size: accounting L1–L6 about 7 large PRs and warehouse WH1–WH5 about 5, each split further
  where a PR would exceed one reviewable change.

## 5. Cross-cutting rules for every phase

* Immutable posted records, reversals instead of edits, idempotent client ids, `company_id` on every
  table, an audit trail for configuration and corrections (the existing ledger patterns).
* A new module (`accounting`) needs a `Module` variant and its permissions in `crates/core/src/modules.rs`,
  `role_grants` in `crates/core/src/auth.rs`, a module backfill migration (like
  `20270110000001_purchasing_module_backfill.sql`) and the router merge in `apps/api/src/lib.rs`.
* New Flutter screens use the repository layer (ADR 0078), concurrent edit protection (ADR 0073)
  on editable documents, and the generic list view (ADR 0081). The inventory and finance pages
  still call `apiProvider` directly and are converted as they are touched.
* Tests: invariants as property tests (debits = credits; stock account = stock valuation; the
  average-cost projection equals a replay of the ledger); integration tests per posting rule; e2e
  for the main flows (invoice, then payment, then reconciliation; receive, put-away, pick, pack,
  ship).
* Tutorial chapters and demo seed data extended for the new flows. Translations for every new label.
* The README, ROADMAP ("Out of scope" loses statutory accounting and bank reconciliation once L8
  lands) and CHANGELOG updated per phase.

## 6. Decisions taken (2026-12-20)

1. **Ledger depth:** both modes, `export` and `book_of_record`, with L8 statutory packs.
2. **Valuation:** weighted average cost from the start (L1b); standard cost is no longer used for
   valuation. FIFO only as a later option.
3. **Analytic dimensions:** several from day one: cost centre, project, division, and dimensions a
   company adds.
4. **Scanning hardware:** both phones (camera) and dedicated scanners (keyboard wedge and Android
   handheld intents), through one scan stream.
