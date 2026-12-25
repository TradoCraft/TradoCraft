# 0142 — Cash flow statement, scheduled financial reports and ledger entries in the report builder

**Status:** Accepted (implemented). Second and last part of phase L6 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0141](0141-financial-reports-and-layouts.md), [ADR 0042](0042-report-builder.md) and
[ADR 0065](0065-scheduled-report-mails.md).

**Context.** The financial reports could be read and downloaded. A profit does not say where the money went, somebody
had to remember to send the reports each month, and a question the fixed reports do not answer could not be asked.

## Decision

1. **The cash flow statement goes by the indirect method and is a layout** of a third kind, `cash_flow`. It starts with
   the result of the periods and adds what the other balance sheet accounts changed by. Every entry balances, so
   these together are the change in cash. The direct method would need to know the reason of every bank movement.

2. **The layout says which accounts are cash**, on the line `cash_opening`. No other line takes those accounts.
   `cash_closing` shows the same accounts at the end of the periods. The opening is the closing less what the accounts
   changed by, so the three always agree with the ledger. The total above them agrees too, unless a layout leaves
   accounts out; those are listed under the report, as for the other reports.

3. **A selector can take the rest** (`rest`): the accounts that no other line names, wherever that line stands. The
   generic layout needs it because "other assets and liabilities" stands before the investments and loans. It goes by
   the kind of the accounts, and by the codes of the generic chart for depreciation and loans. With another chart,
   depreciation is part of the fixed assets and loans are part of the other liabilities, unless they have the subkind
   `loan`; a localisation pack brings a better layout.

4. **Entries of closing and opening journals are no cash flow.** A closing entry moves the result to equity. An opening
   entry brings in balances from another program; its cash is part of the opening.

5. **There is no cash flow per analytic value**, for the same reason as for the balance sheet.

6. **A schedule can send a financial report**: a third source, `financial`, next to a saved report and the helpdesk
   report. It says which report and which periods: the last fiscal period that has ended, its year up to and including
   it, or the last fiscal year that has ended, all counted on the day it is sent in the time zone of the schedule.
   A schedule never reports on a period that is still running. The file is the one of the export endpoint, made by
   the same code, in the language of the company, as PDF, CSV or Excel. The owner needs `accounting.read` when the
   schedule is saved and each time it is sent.

7. **The numbers of a scheduled report come from one snapshot.** The transaction that holds the lock on a schedule cannot
   be one, so the report is read in a second transaction.

8. **The report builder has the lines of posted entries** (`ledger_line`), for who has `accounting.read`: date, number,
   journal, account, period, amounts, VAT code and analytic values. The statements themselves are not in it, because
   their lines come from a layout and cannot be filtered or grouped. Drafts are left out.

## Consequences

* `crates/reports` depends on `crates/accounting`, as it does on `crates/helpdesk`. The accounting crate still reads no
  other module's tables.
* A schedule that runs before any fiscal period has ended fails with that reason and tries again the next time.
* A sale of a fixed asset shows its profit under the operating activities until asset management (L4) can tell it
  apart. It does since [ADR 0144](0144-disposal-of-fixed-assets.md).
* The partner of a ledger line is only shown as its type: the names belong to other modules.
* The app has no editor for layouts yet.
