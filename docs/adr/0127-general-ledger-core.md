# 0127 — General ledger core

**Status:** Accepted (implemented: phase L1 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md), backend
and the Flutter screens). Builds on [ADR 0123](0123-accounting-ledger.md), which fixed the decisions this
phase turns into tables and rules.

**Context.** ADR 0123 decided that TradoCraft keeps a double-entry general ledger in a new
`accounting` crate and schema, and left the tables to the phase ADRs. L1 is the core every later
phase posts into: the chart of accounts, fiscal years and periods, journals, entries and lines,
analytic dimensions and the balances. Nothing posts automatically yet (that is L2).

## Decision

1. **Module `accounting`, crate `tradocraft-accounting`, schema `accounting`.** Permissions
   `accounting.read`, `accounting.write` (draft entries), `accounting.post` (post and reverse) and
   `accounting.admin` (chart, journals, fiscal years and periods, dimensions, settings, rebuild).
   A new role `accountant` has all four plus read access to the documents behind entries
   (customers, products, stock and its cost, purchasing, supplier and customer invoices,
   deliveries, production, reports). The `finance` role and the read-only `viewer` read the
   ledger. The module needs no other module: the ledger reads no other module's tables.

2. **Chart of accounts** (`accounts`): a code unique per company, a name with translations, a kind
   (`asset`, `liability`, `equity`, `income`, `expense`), a free subkind (`receivable`, `bank`,
   `vat`, ...), `reconcilable`, `active` and an optional parent for grouping (no loops). Once posted
   lines use an account, its code and kind are fixed; it can still be renamed or deactivated, which
   stops new postings to it.

3. **Fiscal years and periods.** A fiscal year has monthly periods, generated from its start date
   (a first year may be short or long, up to 24 months). Years cannot overlap. A period is `open`,
   `closed` or `locked`: closing and reopening are audited administrator actions, locking needs a
   closed period and is final. The company settings (`accounting.settings`) hold the mode of
   ADR 0123 (`export` by default, or `book_of_record`) and the **lock date**. Posting into a period
   that is not open is a 409 with code `period_closed`; on or before the lock date it is a 409 with
   code `before_lock_date`; a date in no fiscal year is a 422. Posting holds a share lock on the
   period and the settings row, so a period cannot close under a posting that is running.

4. **Journals** of the kinds `sales`, `purchase`, `bank`, `cash`, `stock`, `general`, `opening`
   and `closing`, with an optional default account (bank and cash). The code is fixed because the
   entry numbers carry it. A posted entry is numbered `CODE/YEAR/NNNNN`, gapless per journal and
   year of the entry date (`core::numbering`, in the posting transaction).

5. **Entries and lines.** An entry is a `draft` (which need not balance and can be changed or
   deleted, with optimistic concurrency on `version`) until it is `posted`. A line has an account,
   a debit or a credit in the company currency (`numeric(18,2)`, one side only, never negative),
   and optionally the document currency with its amount (signed: positive for a debit) and rate,
   a partner (`customer` or `supplier` and its id, not checked against the other modules' tables),
   a tax code with tax grid tags, and a due date. A line in another currency without amounts in the
   company currency is converted at the given rate or at the exchange rate of the entry date
   (half away from zero); without a rate it is a 422. The exchange rates moved from the inventory
   crate to `core::exchange_rates`, so the ledger does not depend on inventory.

6. **Posting checks**, in this order: at least two lines; debits equal credits; the journal, the
   accounts and the analytic accounts are active; every required dimension has a value; the date
   is in an open period after the lock date. Then the entry gets its number and its lines are added
   to the projections, all in one transaction.

7. **Immutable and balanced in the database too.** Triggers refuse any change or deletion of a
   posted entry, its lines or their analytics, and truncation. A deferred constraint trigger checks
   at commit that a posted entry balances and has two lines. Corrections are **reversal entries**:
   a new posted entry in the same journal that swaps every debit and credit (and negates the
   currency amounts), with the same partners, tax tags and analytics, dated as asked (default: the
   original date), linked by `reversed_of` (unique, so an entry is reversed once, else 409
   `already_reversed`). A reversal may use accounts deactivated since and needs no dimension made
   required since.

8. **Idempotent posting API.** Other modules call `post_entry` with a `NewEntry` and a source
   `(kind, id, purpose)` in their own transaction. When the source already has an entry for that
   purpose, that entry is returned and nothing is written (unique index on the source). A failure
   is an error to the caller, whose transaction then writes neither the document nor the entry.
   `journal_of_kind` finds the company's journal of a kind and names the kind when there is none.

9. **Analytic dimensions** (`analytic_dimensions`, `analytic_accounts`, `journal_line_analytics`):
   every company gets `cost_centre`, `project` and `division` and can add more. A line has at most
   one value per dimension (primary key). A dimension can be required on one account or on every
   account of a kind (`analytic_requirements`); an inactive dimension is not required.

10. **Projections.** `account_balances` per account, period and partner (the nil uuid for none) and
    `analytic_balances` per account, period and analytic account are updated in the posting
    transaction, in key order so that concurrent postings wait rather than deadlock. The trial
    balance (per fiscal year and range of periods: opening, debit, credit, closing) and the
    analytic report read them; the account ledger (with running balance and the source document for
    the drill-down) reads the lines. `GET /accounting/integrity` compares both projections with the
    posted lines and lists unbalanced posted entries; `POST /accounting/rebuild` rebuilds them under
    a table lock.

11. **Setup.** `POST /accounting/setup` adds what a company is missing of the generic,
    country-neutral setup: a small chart of accounts, the eight journals, the three dimensions and a
    fiscal year for the current calendar year. It can run again. Company bootstrap (ADR 0047) lives
    in `core`, which cannot call the ledger, so applying a localisation pack at bootstrap comes with
    the packs (L8); until then an administrator runs the setup once.

## Consequences

* L2 can post documents with `post_entry` in their own transaction, with the source link for
  idempotency and the backfill.
* The trial balance does not close income and expense into equity at year end; the closing entry
  and the year-end close are in [ADR 0149](0149-year-end-close.md). Until then the opening balance of a new year includes the result
  of earlier years on the income and expense accounts.
* Partners are ids only; the ledger does not know whether a customer exists. Reconciliation (L3)
  matches lines per partner on the reconcilable accounts.
* The Flutter app has an Accounting section: the entries, the chart of accounts, the journals, a
  keyboard-first entry editor that shows the balance as it is typed (Ctrl+S saves, Ctrl+Enter
  posts, Ctrl+L adds a line that takes the open difference) and the account ledger with the running
  balance, which opens each entry and its source document. Fiscal years, periods, analytic
  dimensions and the settings are still API only. The Rust API client and the web pages do not
  cover the ledger yet.
