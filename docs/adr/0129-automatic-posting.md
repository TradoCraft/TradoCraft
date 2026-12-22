# 0129 — Automatic posting from documents

**Status:** Accepted (implemented: phase L2 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md).
The mappings with their screens, the switch, customer invoices and credit notes, goods receipts,
supplier invoices, the stock moves of shipments, production, counts and manual moves, the
backfill and the export are done.) Builds on [ADR 0123](0123-accounting-ledger.md) and
[ADR 0127](0127-general-ledger-core.md).

**Context.** L1 gave TradoCraft a general ledger that only takes manual entries. ADR 0123 decided
that documents post to it in their own transaction, through mappings from products and VAT rates to
accounts, and that a missing mapping blocks the document instead of filling a suspense account. L2
turns that into tables and rules. It is split into several pull requests, one per group of
documents; this ADR fixes the rules they all follow and is extended as each lands.

## Decision

1. **Automatic posting is a company switch, off by default.** `accounting.settings.automatic_posting`
   is off for every company, existing or new, so nothing changes until an administrator turns it
   on (`PUT /accounting/settings`, audited). The switch can only be turned on when every posting
   role (below) has an account for the company, else 422 with the missing roles. A settings change
   keeps every field it leaves out: the mode, the lock date (`null` clears it) and the switch. Documents post only while the switch is on and the
   `accounting` module is enabled for the company. What was posted before the switch went on is
   posted by the backfill (decision 11).

2. **Account mappings by posting role** (`accounting.account_mappings`). The roles are
   `receivable`, `payable`, `sales_goods`, `sales_services`, `stock`,
   `goods_received_not_invoiced`, `cost_of_goods_sold`, `price_difference`, `stock_adjustment`,
   `scrap`, `work_in_progress`, `service_cost`, `purchase_expense`, `production_labour` and
   `opening_balance` (`GET /accounting/posting-roles`). A role has one account for the company, and every role
   except `receivable`, `payable`, `production_labour` and `opening_balance` can be overridden per product family or per product. The
   most specific mapping wins: product, then family, then company. The ids of families and
   products are not checked against the products tables, because the ledger reads no other
   module's tables; the posting module passes them in. The role and scope of a mapping are fixed;
   its account can change. A company mapping cannot be removed while automatic posting is on
   (409). All changes are audited and need `accounting.admin`.

3. **Tax mappings** (`accounting.tax_mappings`) per direction (`sales`, `purchase`), VAT regime
   (`domestic`, `domestic_reverse_charge`, `intra_eu`, `outside_eu`) and rate. Each has an
   optional VAT account (needed only when there is VAT to post), a tax code, and the tax grid tags
   of the base lines and of the VAT line, for the VAT report of L6. The regimes without VAT always
   use rate 0, whatever rate the document line carries, because what is posted is no VAT.

4. **Setup fills the mappings.** `POST /accounting/setup` adds the accounts the roles need to the
   generic chart (work in progress, scrap, service parts used), maps every role to its account of
   the generic chart, and adds tax mappings for the rates the company's country charges today
   (`core.country_vat_rates`): domestic sales to VAT payable, domestic purchases to VAT receivable,
   and rate 0 without an account for the other regimes. The tax grid tags are left empty for the
   localisation packs. Like the rest of the setup, it only adds what is missing.

5. **A missing mapping blocks the document.** The posting module asks the ledger for an account
   (`account_for`) or a tax mapping (`tax_for`); when there is none, the 422 names the role and
   the product code, or the direction, regime and rate, and says where to add it. Because the
   posting runs in the document's transaction, the document is then not posted either.

6. **Customer invoices and credit notes.** Posting an invoice (`POST /customer-invoices/{id}/post`)
   writes one entry in the company's sales journal, dated on the document date, with the document
   number as reference and the customer name as memo, source `customer_invoice` (a credit note:
   `customer_credit_note`):
   * the receivable is debited with the gross amount, with the customer as partner and the
     document's due date;
   * revenue is credited per account and VAT rate: `sales_services` for service products,
     `sales_goods` for everything else, by product, family or company, with the tax code and the
     base tags of the rate;
   * VAT is credited per rate on the account of the tax mapping, with its tax tags.

   A credit note posts the same lines on the other side. A line with a negative amount (a
   discount line) changes side. Amounts in another currency are converted at the exchange rate of
   the document date, line by line, and the receivable takes the rounding, so the entry balances
   in the company currency; the lines keep the document currency amount and the rate. A document
   worth nothing posts no entry. Posting an invoice again does nothing, through the source link of
   ADR 0127. Legacy invoices registered for the rebate history (ADR 0097) are not posted: they
   belong to the books from before.

7. **Goods receipts.** Booking a receipt against a purchase order
   (`POST /purchase-orders/{id}/receipts`) writes one entry in the company's stock journal, dated
   on the receipt date, with the receipt number as reference and the supplier name as memo, source
   `goods_receipt`:
   * stock is debited per account, by product, family or company (`stock`), with the value of the
     receipt's stock moves in the company currency, that is the order price converted at the rate
     the stock moves were booked at, so the ledger and the stock valuation agree. Each account's
     amount is rounded to cents; the stock moves keep their 8 decimals;
   * goods received not invoiced is credited with the sum of the rounded stock lines, with the
     supplier as partner.

   Each receipt line keeps the value its stock moves took
   (`purchasing.goods_receipt_lines.value`), so the supplier invoice can clear it per order line.

   A receipt worth nothing posts no entry. A retry of a receipt that was booked returns it
   without posting again; a missing mapping refuses the receipt, which is then not booked either.
   Services cannot be received, so every receipt line is stock.

8. **Screens.** The Accounting section of the app has a Posting segment with the switch, the
   account of each role with its overrides per product family or product, and the tax mappings.
   Changes need `accounting.admin`; the switch sends only itself, so it keeps a lock date or mode
   another administrator set meanwhile. An entry posted
   from a goods receipt, a customer invoice or a credit note opens that document.

9. **Supplier invoices.** Approving a supplier invoice (`POST /supplier-invoices/{id}/approve`)
   writes one entry in the company's purchase journal, dated on the invoice date, with the internal
   invoice number as reference and the supplier and its invoice number as memo, source
   `supplier_invoice`:
   * the payable is credited with the gross amount, with the supplier as partner and the due date;
   * VAT receivable is debited per rate on the account of the purchase tax mapping, with its tax
     tags. Supplier invoices have no VAT regime of their own yet, so the `domestic` mapping is
     used;
   * a line of the purchase order debits goods received not invoiced with what the receipts of
     that order line credited there for the units it bills. The units are taken from the oldest
     receipts on, after the units other approved invoices of that order line already cleared, and
     the value is the cumulative value of those units rounded to cents less what was cleared
     before, so invoices that bill an order line in parts clear its receipts in full, also when
     the receipts were booked at different rates. Each part goes to the account the receipt
     credited, and what an invoice line cleared is kept on it (`grni_quantity`, `grni_value`).
     Units of receipts that posted no entry (booked while the switch was off) debit the stock
     account instead, at their stock value, because nothing waits on goods received not invoiced
     for them;
   * a free line debits `purchase_expense`, by product when it has one;
   * stock is debited with what the approval added to the stock value (ADR 0123 decision 4,
     `inventory.cost_adjustments`), per product account, so the ledger follows the stock
     valuation;
   * the price difference account takes the rest: the share of the price difference that had
     already left stock, an exchange difference between the receipt and the invoice, and
     rounding.

   Amounts in another currency are converted at the rate of the invoice date. A dispute that
   withdraws an approval posts the opposite of the approval entry as it was posted, at its rate,
   dated on the day of the dispute, with the stock part as the withdrawal booked it, and frees
   what the invoice cleared for the next invoice. It posts whenever an approval entry is
   outstanding, also with the switch off, and nothing when there is none or when the approval
   entry was reversed by hand. Each approval and
   withdrawal is its own entry (purposes `approval 1`, `withdrawal 1`, `approval 2` and so on).
   Marking an invoice paid posts nothing: payments come with L3.

10. **Stock moves.** Shipping a delivery note, completing a production order, posting a stock count
   and the manual moves of the stock screens (a receipt without a purchase order, an issue, a
   correction, a reversal) write one entry in the stock journal, dated on the day of the move,
   with the moves they made. The source is the document (`delivery_note`, `production_order`,
   `stock_count`), or `stock_move` for a manual move. Each move changes the stock account of its
   product by its value in the company currency; the other side goes by where the stock went or
   came from:
   * a customer (shipments and returns): `cost_of_goods_sold`;
   * a production order (its components, their scrap and its output): the company's
     `work_in_progress`;
   * repair use: `service_cost`;
   * scrap: `scrap`;
   * counts, corrections, receipts without a purchase order and other consumption:
     `stock_adjustment`.

   Transfers between locations of the company post nothing. Each posted move keeps the accounts it was
   posted to, with the supplier on goods received not invoiced (`inventory.move_postings`, also
   written by goods receipts; the receipts posted before it get theirs from their entry when the
   database is upgraded, unless the entry debited several stock accounts: it does not tell which
   account a move went to, so the reversal of such a move is refused until automatic posting is
   turned off for it and its entry is posted by hand). A reversal posts back to those accounts, so
   it posts the exact opposite even when a mapping changed in between; it posts only when that
   move was posted and its entry was not reversed by hand. It locks that entry, as a reversal by
   hand does, and records that it took back part of it (`accounting.partial_reversals`): an entry
   a stock reversal took back in part can no longer be reversed by hand, which would take that
   part back twice; a correction is posted instead. A move worth nothing keeps its accounts too,
   for the adjustment its reversal may post. The cost adjustments a move needed (a reversal restoring the
   average, the value left over when the stock reaches zero) go to `price_difference`, and so
   does the cent left after each account is rounded. A production order puts its output into
   stock at its components plus the labour of its operations; that labour is credited to a new
   role, `production_labour` (one account for the company, 5500 of the generic chart, added to
   companies that ran the setup), so what the order put on work in progress is cleared when it
   completes, also when stock and work in progress share an account, and the rounding of the
   output's unit cost goes to `price_difference`. A stock opening balance (the import) goes to
   `opening_balance`. A retry of a move or a document posts nothing new; a move made while the
   switch was off is not posted then, and neither is its reversal: the backfill posts both. A
   memo longer than the ledger takes (a long note on a move) is cut to its 2000 characters.

11. **Backfill.** `POST /accounting/backfill` posts the documents that were booked while automatic
   posting was off, so the ledger shows them as if it had been on. It needs `accounting.admin`
   and the switch on, and runs in one transaction: everything is posted or nothing is, and an
   error names the document that could not be posted (a missing mapping, a date in a closed
   period, before the lock date or without a fiscal year). With `dry_run` it posts and rolls
   back, so the administrator sees what would be posted and what blocks it. The answer counts the
   documents and the entries per source; the run is audited. One backfill runs at a time per
   company.

   Each document is posted by the rule above that posts it when it is booked, dated as that rule
   dates it (the document date; for stock, the day of its last move), and only when it has no
   entry yet. It can therefore run again, and a document that posted when it was booked, or whose
   entry an accountant reversed, is left alone. Legacy invoices are not posted (decision 6). The
   documents go in this order:
   1. customer invoices and credit notes, in the order they were posted;
   2. goods receipts, oldest first. A receipt is left out while an invoice of its purchase order
      has an approval entry that is outstanding: that approval took the receipt's units to stock,
      because the receipt had no entry (decision 9), and posting the receipt now would count them
      twice. It stays unposted, and its other units reach the ledger when they are invoiced;
   3. the stock, in the order the last move of each document was made: the opening values of the
      average cost (what the stock on hand was worth when it was first valued, source
      `stock_opening_value`), shipped delivery notes, completed production orders, posted counts
      and the moves made on their own (shipment issues that name a sales order line and opening
      balances included). A reversal posts only when the move it reverses was posted, as when it
      is made; the reversal of a receipt move whose accounts are not known is left out, as its
      entry is posted by hand;
   4. approved and paid supplier invoices without an outstanding approval entry, in the order they
      were approved, so the receipts they clear are posted first. Their stock part is what their
      approvals and disputes that never reached the ledger added to the stock value: every
      revaluation of their lines, or those after their last posted withdrawal. A receipt is
      posted under the lock of its purchase order, which an approval takes too, and only if no
      approval took its units in the meantime;
   5. the revaluations booked on supplier invoice lines that were replaced (a draft's lines are
      replaced when it is edited) or deleted since, which no invoice entry takes any more: the
      ones no entry was made with go into one entry of the company (source
      `replaced_invoice_lines`), the stock against `price_difference`, as the approvals and
      withdrawals of those lines would have posted together. Each revaluation it posted is recorded
      (`accounting.posted_revaluations`), so one whose line is replaced after a later run is
      still posted.

   The opening values and the stock opening balances post against a new role, `opening_balance`
   (account 3900 of the generic chart, mapped for the companies that ran the setup), which has
   one account for the company. An opening balance import posts when it is imported once the
   switch is on. Payments are not part of the backfill: they come with L3.

12. **Export.** `POST /accounting/exports` exports the posted entries not exported yet to the
   accounting package, as CSV or as a generic accounting XML (decision 1 of ADR 0123, mode
   `export`; it is offered in both modes). It needs `accounting.post`, because it marks the entries
   as sent; `GET /accounting/exports/pending` shows what it would take and needs
   `accounting.read`. The entries can be limited to some journals and to a range of entry dates;
   what is left out waits for a later export. Drafts are never exported.

   Each entry goes into one export (`accounting.exported_entries`), so the next export takes only
   what was posted since, and an export with nothing to take is refused. One export runs at a time
   per company. An export keeps its file, numbered per company
   (`ledger-export-<n>.csv` or `.xml`), and can be downloaded again
   (`GET /accounting/exports/{id}/file`), which is the way to send a file again that the
   package did not take. Exports and the record of their entries do not change, and making one
   is audited.

   The CSV has a row per line, with the entry (number, date, journal, reference, memo, source and
   the entry it reverses), the account (code, name, kind), the amounts in the company currency
   and in the document currency with its rate, the partner (type, code, name, VAT number), the tax
   code and tags, the due date and the analytic accounts per dimension. Text that starts like a
   formula gets an apostrophe; amounts are plain numbers with a point. The XML
   (`urn:tradocraft:ledger-export:1`) lists the accounts and journals used, then the entries with
   their lines and the same fields. A connector for the API of a particular package can follow
   when one is needed. The export is part of the finance crate, which can read the customers and
   suppliers; the accounting crate reads no other module's tables.

## Consequences

* Turning automatic posting on means an invoice cannot be posted while its revenue or VAT has no
  mapping, or while its date is in a closed period or before the lock date. That is the intent of
  ADR 0123; the error says what to fix.
* The ledger gets the product family and product ids as opaque values. A mapping for a product
  that is later removed stays until an administrator removes it.
* The receivable lines are the base for receivables and payments in L3.
* In mode `export` the package keeps its own numbering: the export gives the TradoCraft entry
  number and id, so an entry can be traced both ways.
* The remaining documents of the plan follow the same pattern: a resolver per role, the entry in
  the source transaction, an idempotent source link, and an integration test per rule.
