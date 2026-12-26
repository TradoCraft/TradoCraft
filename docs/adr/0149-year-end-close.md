# 0149 — Year-end close

**Status:** Accepted (implemented). First part of phase L8 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0127](0127-general-ledger-core.md) and [ADR 0141](0141-financial-reports-and-layouts.md).

**Context.** A company that keeps its official ledger in TradoCraft (mode `book_of_record`) has to close each fiscal year: its
profit or loss goes to equity, and nothing changes in the year after that.

## Decision

1. **Closing a year posts one entry** in the first active journal of the kind `closing`, on the last day of the year. It takes the
   balance of every income and expense account to the equity account of the new posting role `retained_earnings`. A year
   without such balances closes without an entry. The entry carries no analytic accounts: the profit and loss account per cost
   centre leaves closing journals out anyway.

2. **There is no opening entry**, although the plan named one. Balances run on over the years (ADR 0127), so assets, debts and
   equity are already in the next year. An opening entry would count them twice.

3. **Years close in order**, and only after their last day. A preview shows the result, the accounts and what stands in the way: an
   earlier year that is open, draft entries in the year, balances that differ from the entries, no equity account or no closing
   journal. It warns, without refusing, about depreciation that is not posted, automatic posting that is off and a next year
   that does not exist. Closing names the result that was seen; when it changed since, the answer is a 409.

4. **Closing also closes the open periods of the year.** The closing entry itself goes in when periods were closed or locked before,
   and before the lock date, also when an account was switched off since or a dimension became required. Otherwise a
   company that locks its months could never close the year.

5. **A closed year can be reopened** until its last period is locked, the last closed year first. That reverses the closing entry on the
   same day. The periods stay closed, to be reopened one by one. The periods of a closed year cannot be reopened, its closing
   entry cannot be reversed by hand, and no fiscal year can be added before it.

6. **Locking a closed year** locks all its periods. That is final.

7. **Only in mode `book_of_record`.** In mode `export` the accounting package closes the year.

8. **Rights.** Closing and reopening need `accounting.admin` and `accounting.post`, locking needs `accounting.admin`. All three
   are in the audit log.

9. **The app** has a page for fiscal years: it adds a year, closes and reopens months, closes, reopens and locks a year, and
   switches the mode.

## Consequences

- The profit and loss account, budgets and cash flow leave closing journals out and still show a closed year. The balance sheet and
  trial balance include them.
- The result goes to one account. Dividends, reserves and taxes on the result are entries that the accountant makes.
- Closing takes the lock that every posting shares, so postings wait while a year is closed. Changing the status of a period takes it as
  well.
- The Belgian VAT return, client listing, intra-EU listing and annual accounts are later parts of L8.
