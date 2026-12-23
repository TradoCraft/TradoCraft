# 0140 — Aged balances, customer statements and revaluation

**Status:** Accepted (implemented). Phase L3g of the
[payments and bank plan](../superpowers/plans/2026-12-22-payments-and-bank.md). Builds on
[ADR 0135](0135-reconciliation-and-payments.md).

**Context.** The Open items screen shows what is open now. An accountant needs what was open at the end of a month,
by how long it was overdue, and needs it to agree with the trial balance of that month, also when payments were booked
since. A customer who is late needs an overview of what is open. And open invoices in a foreign currency are booked at
the rate of their own date, which is not what they are worth at the end of a year.

## Decision

1. **What was open on a day is computed, not stored.** `accounting.open_on` takes the posted lines up to that day on
   the receivable or payable accounts, less what their reconciliations took. A reconciliation counts from the day of
   its latest line: before the payment was booked, its invoice was open. A reconciliation adds up to zero on its
   account, so the open amounts always add up to the balance of the account on that day. The report shows that balance
   next to them, and says so when they differ.

   When one reconciliation holds several payments, all of them count from the last one: until then the invoice and the
   earlier payments show separately. The total is right on every day; the columns can be higher and lower by the same
   amount.

2. **The accounts of a side** are those of that kind in the chart (`receivable`, `payable`) and the one the posting role
   is mapped to. What has no customer or supplier is a row of its own, because leaving it out would break the
   agreement with the trial balance.

3. **Columns.** Days overdue count from the due date, or the entry date without one. An item is overdue from the day after.
   The columns end at 30, 60 and 90 days unless asked otherwise. A payment or credit that settles nothing yet is
   negative, in the column of its own date. Amounts are in the company currency, and what is owed to a supplier is
   positive.

4. **Customer statements** list the same items in the currency of their documents, with due date, days overdue and
   payment reference, in the customer's language. Revaluations are left out. The part that is overdue is counted
   without payments that belong to no invoice yet. Reading needs `accounting.read` and mailing `accounting.write`; the
   template `customer_statement.typ` can be replaced per company
   ([ADR 0116](0116-company-document-templates.md)). A statement is sent by a person. Reminders that go out by
   themselves are not part of this.

5. **Revaluation is an entry and its reversal.** For a day, the open items in a foreign currency are valued at the
   latest rate on or before that day. The difference with what they are booked at is posted on that day, per account,
   partner, currency and due date, and reversed the day after. The items keep their own rate, so the payment books
   the whole realised difference as before. Gains and losses are posted apart, on the new posting roles
   `unrealised_exchange_gain` and `unrealised_exchange_loss`. They start on the accounts of the realised differences;
   a company whose rules treat them differently gives them their own accounts.

6. **Only what was seen is booked.** The request repeats the gain and loss of the preview, and is refused when they
   changed. A day has one revaluation at a time. Undoing posts the opposite pair on the same two days, because posted
   entries stay. Both days must be in an open period.

## Consequences

* Bank accounts in a foreign currency are not revalued. A bank account in the company currency can hold lines that carry
  the currency of the invoice they paid, so its lines do not tell in which currency the account is kept.
* An item booked in the past, or a reconciliation that is undone, changes the report of that past day, as it
  changes the trial balance. Closing the period prevents the first.
* Revaluing a day and then booking a foreign invoice on or before it leaves that invoice out. Undo the revaluation
  and book it again.
* Whether unrealised gains count as income depends on the country's rules. TradoCraft posts them where the mapping
  says; the company's accountant decides on the accounts.
