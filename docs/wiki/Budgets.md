# Budgets

Plan your revenue and costs for a year, and see during the year how far you are from the plan. Back to the [[User-Guide]].

This works when your company keeps its ledger in TradoCraft (see [[Bookkeeping]]). You need the permission `accounting.read` to look, `accounting.write` to fill in a budget and `accounting.admin` to approve it ([[Users-Roles-and-Modules]]).

## How do I add a cost centre or project?

Open **Accounting > Cost centres** and press **New cost centre or project** (you need `accounting.admin`). Pick the **Type**, such as cost centre or project, and give it a code and a name. Click one in the list to rename it. When a project is finished, switch off **Active**: it can no longer be chosen, and what was booked on it stays.

## How do I make a budget?

1. Open **Accounting > Budgets** and press **New budget**.
2. Give it a name and pick the fiscal year. To start from another budget, pick it under **Copy the lines of**. You can raise its amounts by a percentage.
3. Press **Add a line**. Pick an income or expense account and, if you use them, a cost centre, project or division.
4. Fill in the **Amount of the year**, which is spread evenly over the periods, or choose **Per period** and fill in each one.

Type costs and revenue as normal, positive amounts.

The lines of an account add up. If you plan 1,000 for the workshop and 500 without a cost centre, the budget of that account is 1,500.

## Can I fill it in with a spreadsheet?

Yes. Make the budget first, then press **Import budget lines** (you need the permission `imports.admin`). The columns are in [[Import-Entity-Reference]]. An export of the budget lines gives you a file to start from.

## How do I approve it?

Press **Approve**. The budget can no longer change, and the reports of that year use it. If something changes during the year, press **Copy**, change the copy and approve that one: the reports use the one approved last. **Back to draft** opens an approved budget again.

## How do I compare it with what was booked?

Open **Accounting > Financial reports** and choose **Budget against actual**. Pick the year and the periods.

- **Difference** is what was booked less the budget. For costs, a positive difference means you spent more than planned.
- **% of budget** is how much of the budget was booked.
- Click an account to see its entries.
- **Analytic** shows every cost centre, project or division in its own block, or only one of them. **Without value** is what was planned and booked without one.

You can download it as PDF, Excel or CSV, or have it mailed every month ([[Reports-and-Scheduled-Mail]]).

## My cost centre shows no costs

Choose a cost centre or project on the lines of your supplier invoices, or on the purchase order: the invoice then takes it over ([[Purchasing-and-Inventory]]). What was booked without one is under **Without value**.

Goods that you buy for stock are not a cost yet when they are invoiced, so they do not show here. See the next question.

## How much of the budget is already ordered?

Open **Accounting > Financial reports** and choose **Budget with orders**. You also need the permission `purchasing.read`. For every project (or cost centre, under **Analytic**) you see for the whole year:

- **Budget**: the costs you planned.
- **Actual**: the costs that were booked.
- **Received**: goods received of the purchase orders of that year, at the prices of the order without VAT.
- **Still to come**: what is ordered and not received yet.
- **Available**: what is left of the budget after all of these. Red means more was ordered and spent than planned.

Drafts and cancelled orders do not count. If you book goods from stock as a cost of the project yourself, they count twice: as received and as actual.

## It says there is no approved budget

Approve one, or pick a draft under **Budget**.
