# Reports and scheduled mail

**Purpose:** let people build their own reports over the company's data, share them, export them, and
have a report or the helpdesk figures mailed on a schedule.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Run saved and shared reports | `reports.read` | admin, sales, sales_manager, support, finance, accountant, viewer |
| Create, change and delete one's own reports; share them | `reports.write` | admin, sales, sales_manager |
| Schedule report mail | `reports.schedule` | admin, sales_manager |

The Reports module must be on ([[Users-Roles-and-Modules]]). Scheduling is a separate permission on
purpose: it sends company data out of the application, possibly to outside addresses.

**Where:** web app, **Reports** (`/app/reports`); **New report** (`/app/reports/new`) and **Schedules**
(`/app/reports/schedules`) are buttons on that page. Flutter: **Reports**, with a **Scheduled mails** page.

## What a report can be about

A report starts from one **object**. A user only sees the objects they may read, and running a report needs
the read permission of every object in it, checked for whoever runs it (not the author).

| Object | Needs | Can be combined with |
|---|---|---|
| Customers | `customers.read` | Quotations, Orders |
| Quotations | `quotations.read` | Customers, Orders |
| Orders | `orders.read` | Customers, Quotations |
| Products | `products.read` | on its own |
| Current stock | `inventory.read` | on its own |
| Helpdesk tickets | `helpdesk.read` | on its own |
| Ledger entries (the lines of posted entries) | `accounting.read` | on its own |

Up to two related objects can be added to a report, each linked to one already in it (customer to
quotation, customer to order, quotation to order). The cost fields of stock additionally need
`inventory.cost`. Reports only ever show the active company's data; customers, which are shared
between companies on one server, are shown with your company's commercial terms. There is no way to put
free text or SQL into a report.

## Build a report

1. **Reports**, **New report**.
2. **Name**, **Description**, and **Share with company** (otherwise private to you).
3. **Object**, and **Related objects**.
4. **Columns**: choose the **Field**, optionally a **Heading** and a **Summary** (Count, Sum, Average,
   Minimum, Maximum).
5. **Filters** (up to 20): **Field**, **Operator** (Equals, Does not equal, Greater than, At least, Less
   than, At most, Contains, Starts with, In list, Is empty, Is present) and **Filter value**. For **In list** the web app
   wants a JSON array, for example `["A","B"]`; in the Flutter app separate the values with commas. **Match filters**:
   All or Any.
6. **Grouping** (up to 3 fields; dates can be grouped by Day, Month or Year) and **Sorting** (up to 5
   columns, **Ascending** or **Descending**).
7. **Run preview** to check it, then save.

Date filters can use relative values instead of a fixed date: today, yesterday, this or last week (weeks
start on Monday), month, quarter or year, "last N days" and "next N days" (1 to 3660). Choose them in the Flutter
app, with **Relative to today**. The saved report
stays live, so "last month" always means the month before the day it runs. Charts (bar, line or pie over a
grouping) are part of the report definition and are drawn in the Flutter app; the web builder shows the
table and totals.

The names of the objects and fields, and the headings you did not type yourself, appear in the language of the app.

A report is **private** (owner only) or **shared** with the company. Everyone with `reports.read` can run
a shared report; only its owner or an administrator can change or delete it.

## Run and export

Open a report and press **Run report**; results come 100 rows a page in the web app, with totals for
summaries. **Export CSV**, **Export PDF** and, in the web app, **Export ODS** download the file. Limits: CSV and ODS at most
20,000 rows; PDF at most 2,000 rows (add filters or group the report, or use CSV). The files are
in the language of the app. Exports use the same day as the screen, so rows, totals and files agree even
if you cross midnight.

## Scheduled mail

**Where:** **Reports**, **Schedules**; needs `reports.schedule`. You must also be able to run the report
yourself.

1. **New schedule**. **Name**.
2. **Source**: **Saved report** (choose it; it must be yours or shared), **Helpdesk** or **Financial report**. For Helpdesk
   choose the **Table** (Volume, Backlog by status, priority, team or owner, Times, SLA, SLA breaches by team,
   Top categories, Top tags, Time by user) and a **Period** (Yesterday, Last 7 days, Last week, Last 30
   days, Last month), optionally **Group by** Day or Week, **Category**, **Team ID**, **Owner ID**.
   For a [[financial report|Financial-Reports]] (needs `accounting.read`) choose the report, for example
   the balance sheet, the depreciation table or the budget against actual, and the periods: the
   last fiscal period that has ended, the fiscal year up to that period, or the last fiscal year that has ended.
   A period that is still running is never sent.
3. **Frequency**: Daily, Weekly (**Weekday**, 1 = Monday ... 7 = Sunday) or Monthly (**Day of month**, 1 to 28).
4. **Send time** (HH:MM) and **Time zone** (default `Europe/Brussels`). 07:00 stays 07:00 across the
   daylight saving change.
5. **Format**: CSV or PDF; for a financial report also Excel.
6. Recipients: **Member IDs** (colleagues; active members of the company, they receive the mail in their
   own language) and/or **Email addresses** (comma separated; company default language). At least one,
   at most 50. One separate mail is sent per recipient. The report in it is always in the company default language.
   In the Flutter app you pick the **Colleagues** from a list.
7. **Active**, then save.

**Result:** the table lists each schedule with its source, cadence, **Next run (UTC)** ("Paused" when
inactive) and the last status or error. Actions: **Edit**, **Test send** (**Send now** in the Flutter app; **Queue report**: queues the mail
now without moving the next run; the message says "Queued N email(s)") and **Delete**.

Things to know:

- **A run uses the owner's permissions at the moment it runs.** If the owner leaves, is deactivated or
  loses a permission, the run is recorded as failed with the reason, nothing is sent, and the schedule
  waits for its next time. There is no failure mail; look at the last status in the table.
- Everyone who receives the mail gets the file built with the owner's rights, so choose recipients with
  care.
- If the worker was down for days, one mail is sent when it returns, not one per missed day.
- Mail is sent by the background worker. Outside a live environment it is written to files instead of
  sent ([[Environments-and-Testing]]).
- A schedule saved by an administrator for somebody else's report becomes the administrator's schedule.
- Deleting a saved report deletes its schedules.

Background: [ADR 0042](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0042-report-builder.md)
and [ADR 0065](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0065-scheduled-report-mails.md).

## Common problems

- **A colleague cannot open a shared report.** They lack the read permission of one of its objects, or
  that module is switched off for them.
- **"The report has more than N rows..."** Add filters, group it, or export as CSV.
- **The schedule shows a failure.** Read the reason in the last status: usually the owner lost access, the
  report was deleted, or it exceeds the row limits.
- **Nothing arrives.** Check the worker strip ([[Audit-Trail-and-Worker-Health]]) and the mail settings
  ([[Mail-and-Mailboxes]]).
- **Not documented yet:** dashboards, report folders and sharing with single roles do not exist.
