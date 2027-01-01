# 0135 — Reconciliation, open items and payments

**Status:** Accepted (implemented: phase L3 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md).
Reconciliation, open items, payments, the invoice payment state, supplier credit notes and payment
runs are done, bank statements in [ADR 0139](0139-bank-statements.md), and aged balances and
customer statements in [ADR 0140](0140-aged-balances-statements-and-revaluation.md).) Builds on [ADR 0123](0123-accounting-ledger.md),
[ADR 0127](0127-general-ledger-core.md) and [ADR 0129](0129-automatic-posting.md).

**Context.** L2 posts customer invoices to the receivable and supplier invoices to the payable,
each line with its partner and due date. Nothing yet says which of them are paid: a payment is a
manual entry, and the receivable balance of a customer is all that shows. ADR 0123 decided that
the payment state of an invoice comes from reconciliation (decision 7) and that L3 brings
receivables, payables, payments and bank statements.

## Decision

1. **Reconciliation.** A reconciliation matches lines of one reconcilable account and one partner
   (or of no partner) from posted entries: an invoice with its payment, a credit note with its
   invoice, a payment with several invoices. It is stored as `accounting.reconciliations` and its
   `accounting.reconciliation_lines`, one per journal line it takes, with what it took in the
   company currency and in the line's currency, signed as the line. A line can be taken in part
   by several reconciliations; what it has not given yet is its **residual**
   (`accounting.line_residuals`). The amounts of a reconciliation add up to zero.

   `POST /accounting/reconciliations` (`accounting.post`) takes the lines and matches the debits
   with the credits up to the smaller side, the oldest due first; the larger side keeps the rest
   open. Lines that all carry one foreign currency are matched by their foreign amounts.

2. **Exchange differences.** When foreign lines booked at different rates are matched, what they
   took in the company currency does not add up to zero. An **exchange difference entry** in the
   general journal, dated on the latest of the lines, books the rest on the account and partner
   against the new posting roles `exchange_gain` (account 4950) or `exchange_loss` (6900), and its
   line on the account is part of the reconciliation. A part payment realises the difference of
   its part.

3. **Unreconcile.** `DELETE /accounting/reconciliations/{id}` undoes a reconciliation: its lines
   are open again by what it took, and its exchange difference entry is reversed. Both are
   audited. `GET /accounting/reconciliations?line_id=` lists what took a line.

4. **Reversals.** A posted entry with a reconciled line cannot be reversed until the
   reconciliation is undone (409). Reversing an entry matches its lines on reconcilable accounts
   with those of the reversal, so neither stays open; the migration does the same for the
   reversals made before.

5. **Open items.** `GET /accounting/open-items` lists the lines of reconcilable accounts with a
   residual, with the entry, the due date and the partner's name, filtered by partner type,
   partner and account, the oldest due first. It is part of the finance crate, which can read the
   customers and suppliers.

6. **Payments.** `POST /accounting/payments` (`accounting.post`) registers a customer receipt or a
   supplier payment: an entry in a bank or cash journal, between the journal's default account
   and the receivable or payable of the partner, in the payment's currency at the rate of its
   date. It is reconciled with the open items it settles in the same transaction; with none, it
   stays open on the account to reconcile later. An **early-payment discount** settles the rest of
   those items on the new roles `discount_granted` (6050, for customers) or `discount_received`
   (4960, for suppliers); its VAT is not corrected. The payment is audited.

7. The four new roles are mapped to the accounts of the generic chart by the setup, and by the
   migration for the companies that ran it, so automatic posting stays complete.

8. **Screens.** An **Open items** segment in Accounting lists the open items of customers or
   suppliers. Items of one partner can be reconciled, or settled with a payment that is
   pre-filled with what they leave open; a reconciliation can be undone from its message.

9. **Payment state.** Whether a supplier invoice, a customer invoice or a credit note is paid
   follows from its entries: what their partner lines leave open (`accounting.source_balances`,
   per source document, in the document currency, leaving out entries that were reversed). The
   documents carry `amount_due` and `payment_state` (`not_paid`, `partial` or `paid`), null while
   the document is not in the ledger, and their lists filter on `payment_state`. The supplier
   invoice `paid` status, `paid_at`, `payment_reference` and `mark-paid` of ADR 0046 are removed
   (ADR 0123, decision 7): the migration makes paid invoices `approved`. This is a **breaking
   change**.

10. **Matching what belongs together.** Posting a customer credit note reconciles it with the
    invoice it credits, as far as the invoice is open, and an invoice that reaches the ledger after
    its credit notes (the backfill) is matched with them; each backfill also matches the pairs
    that two transactions posted at the same time without seeing each other. A credit note is
    booked on the receivable of its invoice (and an invoice on that of its credit notes) unless the
    account was deactivated since: then on the current mapping, and both stay open for a
    correction. A payment is booked on the account of the items it settles when they are all
    invoices and credit notes of its side, else on the mapping, so a changed mapping does not keep
    them apart and a selection cannot steer a payment to another kind of account. Withdrawing a supplier invoice approval (a
    dispute) reconciles the approval's partner lines with the withdrawal's, which mirror them; an
    approval with payments matched to it is not withdrawn (409) until they are undone. The
    migration matches the withdrawals and the credit notes in the company currency posted before;
    foreign credit notes posted before are matched on the Open items screen. What is open is read
    from the reconciliations, so a document keeps its state when its account stops being
    reconcilable.

11. **Screens.** Supplier invoices show their payment state and what is due, in the list and on
    the invoice; *Mark as paid* is gone, payments are registered on the Open items screen. The
    customer documents show their payment state. The purchasing tutorial ends after the dispute.

12. **Supplier credit notes.** A supplier credit note is a supplier document of kind
    `credit_note` (`finance.supplier_invoices.kind`, default `invoice`) that credits an approved
    invoice of the same supplier: `POST /supplier-invoices/{id}/credit-notes` registers a draft
    whose lines each name the invoice line they credit (`credited_line_id`), with a quantity and a
    unit price (by default the line's); the VAT rate, product and description are the line's, the
    supplier and currency the invoice's. A credit note has no purchase order and its lines no order
    lines, so the three-way match, the billed quantities, the goods received not invoiced and the
    stock revaluation leave it out. Its match checks instead that no invoice line is credited for
    more than it billed, net or VAT, counting the approved credit notes (`over_credited`): the VAT
    of a credit is cut to what is left of the line's, and a credit of the rest of a line takes the
    rest of its VAT, so crediting in parts does not round to more; a draft whose VAT no longer
    fits after other credit notes were approved is registered again. It is approved only
    when that holds, without override, while its invoice is approved, under the invoice's lock.
    Its approval posts in the purchase journal (source `supplier_credit_note`): the payable of the
    invoice's approval is debited with the gross, VAT receivable credited per rate, and the net
    credited to the price difference account for a line that credits an order line, or to purchase
    expense for a free line; the stock is not revalued, since goods are not returned through it.
    It is matched with the invoice as far as the invoice is open; what is left is a refund due
    from the supplier, registered on the Open items screen. Disputing a credit note undoes that
    matching and withdraws its approval (a credit note with a refund matched to it is not, 409); an
    invoice with approved credit notes is not disputed, and one with any credit notes keeps its
    lines and is not deleted (409). The backfill posts credit notes after their invoices. Lists
    filter on `kind` and `credited_invoice_id`. The app registers credit notes from an approved
    invoice; the web client shows them.

13. **Bank statements** are decided in [ADR 0139](0139-bank-statements.md): bank accounts
    (`finance.bank_accounts`), CODA and CAMT.053 files, proposals and their confirmation.

14. **Payment runs.** Two permissions guard paying suppliers: `payments.write` prepares runs and
    enters supplier bank accounts (the *finance* and *accountant* roles), `payments.approve`
    approves runs and confirms accounts (the *accountant* role).

    **Supplier bank accounts** (`/finance/suppliers/{id}/bank-account`,
    `finance.supplier_bank_accounts`): one per supplier, an IBAN (checked, stored without spaces),
    an optional BIC (of the form both versions of the file take) and an optional holder when it
    differs from the supplier's name. An IBAN outside the euro payment area is refused. A new account,
    or a change of its IBAN, BIC or holder, waits for a **second person's confirmation**
    (`.../confirm`, with the IBAN, BIC and holder the confirming person saw, so a change made
    meanwhile is not confirmed unseen) before a run can pay it, since a false "our account has changed" mail is the
    usual fraud. The person who entered it cannot confirm it unless the company lets **one person
    pay alone** (`payments_one_person` in the finance settings, changed with `payments.approve`).
    `GET /finance/supplier-bank-accounts?unconfirmed=true` lists those waiting. Every change is
    audited.

    **A run** (`finance.payment_runs`, numbered `PAY`) pays from one of the company's active bank
    accounts (ADR 0139) in euros whose journal is active with a default account (`GET
    /finance/payment-runs/bank-accounts`). Preparing it (`POST /finance/payment-runs`) takes the
    approved supplier invoices in euros due by a date, not in another live run, less the open
    credit notes of the same suppliers: one transfer per supplier, to its confirmed account, with
    the invoice's **payment reference** (`remittance_reference`: a Belgian structured
    communication or an RF creditor reference, whose check digits must be right, or free text of
    at most 140 characters) when the transfer pays one invoice, else a text naming the invoices
    and credit notes; only a structured reference that was entered is written as one. Suppliers
    without a confirmed account, with an approved credit note not in the ledger yet, with a payment
    (or another open debit) not matched with an invoice yet, or whose invoices net to nothing or
    less, are left out and named: a payment booked without its invoice would otherwise be made
    twice. Only the accounts of what is owed to suppliers count, so an advance that is to stay open
    is booked on an account of its own. The day the bank pays is today or later, at most a year ahead.
    A run goes `draft → approved → exported → executed`, or is `cancelled`:

    * a **draft** run is approved by a second person (unless one person may pay alone), once every
      transfer still goes to the supplier's confirmed account as prepared and its invoices are
      still open;
    * exporting an **approved** run makes its SEPA credit transfer file (`pain.001.001.03`, written
      by `tradocraft_bankfiles::pain`, which can also write `pain.001.001.09`) once: every download
      gives the same bytes and message and payment information id (the run's number), so the bank
      recognises a double upload. The batch has the category purpose `SUPP`; each transfer's
      end-to-end id is the run's number and its sequence. The bank accounts have no BIC yet, so
      the debtor's bank is left out, as SEPA allows. `scripts/validate-payment-files` checks the
      sample files against the ISO 20022 schemas in CI, and a test checks that they are what the
      code writes. Outside a live environment no file is made or downloaded unless
      `ALLOW_PAYMENT_FILES_IN_NON_LIVE` is set, since a copy of live data would otherwise yield a
      file the bank accepts;
    * the file is **not given out** any more once it could pay twice or to the wrong account: the run
      is cancelled, a transfer was taken out after the file was made, or, before the run was
      executed, an invoice was paid otherwise or a supplier's account changed;
    * an **exported** run is executed by the statement movement of the batch (ADR 0139): the CAMT
      reader keeps the batch's payment information id, and a payment of the run's total on its
      bank account is proposed with the run (reason `payment_run`), certain when the bank gives
      the run's number back as the batch or in the text, likely when it is the only run of that
      amount. Confirming the statement, or booking the movement with `payment_run_id`, executes
      the run on the movement's date (confirming names the run that was seen); a company that
      imports no statements books it on a date entered by hand. One entry in the bank's journal
      credits the bank with the total and settles each supplier's invoices less its credit notes;
      invoices and credit notes that cancel out on a payables account get two opposite lines
      there, so that they are settled with the rest and opened again with it. Undoing the
      movement reverses it and takes the run back to exported. A run booked by hand is undone in
      the run (`.../undo-execution`). Its entry is not reversed in the ledger by hand, which would
      leave the run executed with its invoices open. A run executed by hand is linked to its movement as a
      payment registered before;
    * a transfer is taken out of a draft run, or of an exported run with the confirmation that the
      bank rejected it; a
      run that was not executed is cancelled, once its file was made only with the confirmation
      that it was not uploaded. Their invoices are open again.

    An invoice in a live run has the payment state `in_payment` and cannot be disputed or credited
    (its file pays it in full); the bank account of a run that is not executed or cancelled keeps
    its IBAN, currency, journal and state. Making the file checks again that every item is still
    open and every account still the confirmed one, as approving does. Matching credit notes with their invoices leaves the items of a live
    run alone, and matches each supplier credit note on its own. Every step is audited. The app's Finance section has *Payment runs* (prepare, approve, make and
    download the file, book as paid, take out a transfer, cancel) and *Supplier bank accounts*
    (enter, change, confirm, remove; a filter for those waiting) for `payments.write`; the finance
    settings have the one-person switch; a supplier invoice takes its payment reference; and the
    bank screen proposes the run a movement executes. Environment copies made anonymous get fake
    supplier IBANs and empty payment files.


## Consequences

* Customer and supplier balances can be read per item, which aged balances and customer
  statements need.
* A company that does not keep the ledger (automatic posting off) no longer records that a
  supplier invoice is paid: its invoices have no payment state.
* Invoices paid before the upgrade show as not paid until their payments are registered and
  matched on the Open items screen.
* The VAT on an early-payment discount is left for the countries that require its correction.
* A supplier credit note does not take goods back out of stock or change their cost: a return of
  goods to the supplier is left for a later phase.
* Bank statements are imported with `accounting.post`; the `payments.*` permissions guard only
  the payment runs and the supplier bank accounts. A payment file has not yet been tried with a
  bank.
