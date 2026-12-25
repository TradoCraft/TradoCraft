# 0146 — Budgets per account and analytic value, compared with what was booked

**Status:** Accepted (implemented). First part of phase L5 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0127](0127-general-ledger-core.md), [ADR 0141](0141-financial-reports-and-layouts.md) and
[ADR 0067](0067-data-import-framework.md).

**Context.** A company wants to plan its revenue and costs for a year and see during the year how far it is from the plan, for
the company and per cost centre, project or division.

## Decision

1. **A budget belongs to one fiscal year** and is a draft or approved. A year can have several, for example a first one and a
   revision. An approved budget does not change. Someone with `accounting.admin` approves it and can take it back to draft; both
   are in the audit log. A change of the lines also moves the version of the budget on, so nobody approves lines they have not seen. Reports use the budget of the year that was approved last, unless another one is chosen.

2. **Only income and expense accounts have a budget.** An amount is positive for a revenue on an income account and for a cost on
   an expense account, so nobody types minus signs for normal amounts. An account in a budget keeps its kind.

3. **A line is an account with a combination of analytic accounts**, at most one per dimension, as on a journal line. A
   combination is in a budget once. The amounts are per fiscal period, in the company currency.

4. **The lines of an account add up.** A line without analytic accounts is what is planned without one; it is not a total that the
   other lines are part of. A cost for a cost centre and a project together is one line with both.

5. **Entry** is by an amount for the year, spread evenly over the periods to the cent, or by an amount per period. A new budget can
   copy another one, also of another year, with a percentage on top. The import entity `budget_lines` writes the lines of drafts, with
   the same two ways to give amounts. It does not create budgets.

6. **Budget against actual** shows per account the budget, what was booked, the difference (actual less budget) and the actual amount in
   percent of the budget, over whole periods. It is for the company, for one analytic account, or in a group per value of a
   dimension with a last group for what has none, so that the groups add up to the company. Entries of closing journals do not
   count. An account opens its ledger over the same days, and the ledger can now be limited to one analytic account, or to
   the lines without a value of a dimension, and leaves out the closing entries when it is opened from this report.

7. **The report is also a file**, `budget`, in PDF, Excel and CSV, and by e-mail on a schedule.

## Consequences

- A year without an approved budget has no report by default: it says so, and a draft can be chosen. A scheduled mail of such a year
  fails with that message.
- Purchase orders and invoices do not carry a cost centre or project yet. What the automatic posting books therefore has no value in the
  report per dimension, unless it comes from an entry or an asset that has one.
- **Second part of L5:** a cost centre and project on purchase orders and supplier invoices, then the committed amount (open purchase
  orders) per project, and the warning when an order would exceed a budget.
