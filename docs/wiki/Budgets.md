# Budgets

Plan your revenue and costs for a year, and see during the year how far you are from the plan. Back to the [[User-Guide]].

This works when your company keeps its ledger in TradoCraft. You need the permission `accounting.read` to look, `accounting.write` to fill in a budget and `accounting.admin` to approve it ([[Users-Roles-and-Modules]]).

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

Orders and invoices do not have a cost centre or project yet, so what TradoCraft books for them is under **Without value**. Entries from other programs and the depreciation of [[Fixed-Assets]] can have one.

## It says there is no approved budget

Approve one, or pick a draft under **Budget**.
