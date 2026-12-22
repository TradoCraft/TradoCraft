# 0135 — Reconciliation, open items and payments

**Status:** Accepted (implemented in part: phase L3 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md).
Reconciliation, open items and payments are done; the invoice payment state, supplier credit
notes, bank statements, payment runs, aged balances and customer statements follow in later pull
requests of L3.) Builds on [ADR 0123](0123-accounting-ledger.md),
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

## Consequences

* Customer and supplier balances can be read per item, which aged balances and customer
  statements need.
* Until the invoice payment state follows from reconciliation, the supplier invoice `paid`
  status and `mark-paid` of ADR 0046 stay as they are; a later part of L3 replaces them.
* A withdrawal of a supplier invoice approval posts an opposite payable line; it is not matched
  with the approval automatically.
* The VAT on an early-payment discount is left for the countries that require its correction.
