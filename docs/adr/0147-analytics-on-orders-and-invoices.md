# 0147 — Cost centre and project on purchase orders and supplier invoices, and orders against the budget

**Status:** Accepted (implemented). Second part of phase L5 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0129](0129-automatic-posting.md) and [ADR 0146](0146-budgets.md).

**Context.** Budgets can be per cost centre and project, but what the automatic posting booked from supplier invoices had neither.
And a project can be over its budget long before the invoices arrive, when the orders are placed.

## Decision

1. **A purchase order has analytic accounts as a whole**, at most one per dimension, like a journal line. **A supplier invoice has
   them per line.** A line that does not say otherwise takes those of the purchase order; a credit note line has those of the line it
   credits. A change that gives them for no line at all comes from a program that does not know them: the lines it leaves in place keep
   theirs. Only active ones can be chosen; one that is switched off later stays on the documents that have it.

2. **They are booked on what is an expense.** A free line posts to its expense account with its analytic accounts, and a fixed asset
   made of a line takes them over; its value leaves the expense account with those of the line, also when the asset got others. What clears goods received not invoiced, and what goes to stock, VAT or the supplier, has none. The
   price difference of an invoice takes those of the order lines when they are the same on all of them, else none. A dispute takes back
   the entry with the same analytic accounts. Closing a cost centre or project later does not keep its invoices from being approved, credited or disputed,
   nor its assets from being activated, depreciated or sold.

3. **An order counts with its whole net amount.** Order lines are products for stock, and stock is no expense: what is received goes to
   a balance account and does not appear in the expenses of a budget. If only open orders counted, a project would look cheaper as soon
   as its goods came in. So orders are shown as **received** and **still to come**, at the prices of the order without VAT, in the
   fiscal year of the order date and at the exchange rate of that day. Drafts and cancelled orders do not count.
   Available = expense budget − booked expenses − received − still to come.

4. **The warning is advice.** A draft order says by how much it goes over what is left for each of its analytic accounts, and approving
   it asks for a confirmation. Approval stays possible, also when the check cannot be made. A value without an expense budget in the
   approved budget of that year gives no warning.

5. **Who sees what.** Everyone who sees purchase orders or supplier invoices can read the list of analytic accounts, to choose from it.
   The check needs `purchasing.read` and gives only the excess, not whether there is a budget; the amounts of the budget and what was used need `accounting.read`. The
   report per value needs both.

## Consequences

- The report **Budget with orders** (`GET /purchase-orders/budget-report`) is per value of one dimension, for a whole year, on the screen
  only. It lives in the purchasing module, because accounting does not know orders.
- Goods that leave stock for a project are not booked on that project. Materials that are first ordered for a project and then booked as
  an expense by hand on that project count twice in what is available. Analytic accounts on stock issues would solve both.
- A budget and the orders against it are compared per value in total, not per account.
- Orders and invoices from before this change have no analytic accounts.
- Cost centres, projects and the values of other dimensions are added, renamed and switched off under **Accounting > Cost centres**
  (`accounting.admin`). New dimensions are still added through the API.
