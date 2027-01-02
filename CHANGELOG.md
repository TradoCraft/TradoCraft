# Changelog

All notable changes to TradoCraft are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) as described in [docs/RELEASING.md](docs/RELEASING.md).
Before 1.0.0 a minor version may contain breaking changes; they are listed under **Changed** or
**Removed** and marked **Breaking**.

This file was started after v0.3.0. The entries for v0.2.0 and v0.3.0 were reconstructed from the git
history and the status table in [docs/ROADMAP.md](docs/ROADMAP.md); they name the main user-visible
changes, not every commit. Items in the roadmap are linked to their ADRs in [docs/adr/](docs/adr/).

## [Unreleased]

### Security
- Import: a small Excel file that repeats one long text in many cells is refused once the cells hold more text than an unpacked file may.
  It could use gigabytes of memory and stop the server.
- Repairs, field jobs and planning proposals: a colleague without the right is refused at once. Some answers told them whether a
  record exists before refusing; nothing could be read or changed.
- A test calls every route of the API and fails when one does not check the rights of the user (ADR 0164).
- TLS uses `aws-lc-rs` instead of `ring`, with post-quantum key exchange preferred.
- Outgoing HTTPS requests trust the certificate store of the operating system instead of a built-in list.

### Added
- Web UI: **counting serial numbers** (ADR 0159), so far only in the app. Under **Inventory > Cycle Counts > Serial numbers** you scan every unit at a
  location. An inventory administrator then sees what is missing, chooses what to do with each unit, and posts the count.
- Web UI: **recalls** (ADR 0162), so far only in the app. Click **Call back** on the trace of a lot or serial number to get the list of customers who
  received it, write to them in their own language, note what you agreed with each, and close the recall when everybody was dealt with.
- Web UI: **trace of a lot or serial number** (ADR 0161), so far only in the app. Click **Trace** on the page of a lot or on a serial number to see where it
  came from, what it was made of and used in, and which customers received it. A warning at the top says when customers may be missing.
  **← Lots** on the page of a lot goes back to the list as you had it.
- Custom reports: **the names of the data and the headings are translated** to Dutch, French, German and Spanish, in the app and in the CSV and PDF
  files. They follow the language of the app; a scheduled mail follows the language of the company.
- Tutorial: **chapter 45, "Who still has to pay?"**, with a video: late customers, a statement by mail, and a payment of a part.
- Tutorial: **chapter 44, "Write it once"**, with a video: a help article that answers two customers, each in their own language.
- Tutorial: **chapter 43, "First things first"**, with a video: an automation rule that puts the urgent mail of the helpdesk on top.
- Tutorial: **chapter 42, "Who buys the most?"**, with a video: a report of your own, from a question to a chart, a PDF and a weekly mail.
- Web UI: **the quality of a lot** (ADR 0160), so far only in the app. **Inventory > Lots** lists the lots with their status, page by page and with a search,
  in place of the tab that showed at most 500. On the page of a lot, put it in quarantine, block it or release it, and see where it is and what was decided.
  **Quarantine on arrival** sets the products and suppliers whose new lots start in quarantine.
- Web UI: **stock accuracy** (ADR 0158), so far only in the app. **Inventory > Cycle Counts > Stock accuracy** shows how often the stock was exactly
  what was counted, in total, by class and by month, and the products with the largest differences.
- Web UI: **planned counts** (ADR 0157), so far only in the app. **Inventory > Cycle Counts > Planned counts** shows how far the counting of each
  class is, makes a count at once, and lists the products with their class. The settings, with the difference above which is counted again, and the
  class of a product can be set too. Counts made by the plan are marked **Planned**.
- Web UI: **filling picking locations from storage** (ADR 0156), so far only in the app. **Inventory > Fill picking locations** shows the locations
  that hold less than their minimum and where in storage the goods are; scan the goods and then the picking location, or do it by hand. The minimum
  and maximum per product can be set too.
- Web UI: **transfers between warehouses in two steps** (ADR 0155), so far only in the app. **Inventory > Transfers between warehouses** lists
  what is on its way. Fill a transfer by scanning or by hand, send it, and receive it at the other end, in parts too. What comes back or got lost is booked there
  as well. The stock per product shows what is on its way.
- Web UI: **putting received goods away** (ADR 0154), so far only in the app. **Inventory > Put away** shows what stands in receiving and
  where it goes; scan the goods and then the place, or do it by hand. The put-away rules, and the type and limits of a location, can be set too.
- Web UI: **picking and packing** (ADR 0144), so far only in the app. **Delivery > Pick lists** plans what is picked together, and guides the
  picker by scanning or by hand, also when less is found than asked. **Pack** on a delivery note puts the goods in packages, prints packing
  slips and labels, and ships. The zone and pick order of a location, and the GS1 company prefix, can be set too.
- Web UI: **planning screens that so far were only in the app**. A delivery date per line on draft quotations and draft orders; **Demand
  forecasts** under Planning; **Find a free slot** on the planning board and the production order; and **Order of the work** per work centre on
  the planning board. The planning board now also lists late work.
- Production: **find a free slot** for an operation (ADR 0163), on the work-centre board and on the production order. It lists the first free days on
  the work centres of the same division, around the work planned there, and moves the operation to the one you choose.
- Production: **the order of work within a day** (ADR 0163). On the work-centre board, open the work of a work centre and drag it into the order in
  which it is to be done.
- Purchasing: **order days and closures of a supplier** in the app. On a supplier, choose the weekdays on which it takes orders, and add the
  periods in which it is closed. The planning works around them.
- Sales: **a delivery date per line** in the app, on draft quotations and draft orders. A line without one follows the order.
- Planning: **demand forecasts** (ADR 0109). **Planning proposals > Demand forecasts** says how many of a product you expect to sell per month or
  week. The planning proposes what to buy and build for it in time; confirmed orders due in the period are taken off, so nothing counts twice.
- Planning: **automatic planning** (ADR 0108). Under **Planning proposals**, click **Automatic planning** and choose the days and times. The worker
  then looks what to buy and build by itself. The page shows when the next run is, and why the last one failed.
- Inventory: **recalls** (ADR 0162). Click **Call back** on the trace of a lot or serial number. The recall lists the customers who received it and
  what each received, until every one was dealt with. **Write to the customers** sends them a mail in their own language, also when they
  unsubscribed from mailings. **Stock > Recalls** lists the recalls.
- Inventory: **trace of a lot or serial number** (ADR 0161). Click **Trace** on a lot or serial number to see where it came from, what it was made of,
  what it was used in and which customers received it. It says so when that list may be too short.
- Inventory: **quality of lots** (ADR 0160). **Inventory > Lots** lists the lots. Put a lot in quarantine or block it with a reason, and it can no longer
  be reserved, shipped or used, wherever it lies. An inventory administrator releases it. New lots of chosen products or suppliers can start
  in quarantine. Reserving again on an order replaces stock in a lot that cannot be used, also an expired one, by good stock.
- Inventory: **counting serial numbers** (ADR 0159). **Stock counts > Serial numbers**: scan the units at a location and see which are missing
  and which belong somewhere else. After approval missing units are written off or moved, and units that were found are booked at the location.
- Inventory: **blind counts, recounts and stock accuracy** (ADR 0158). Who counts no longer sees what is expected; only inventory administrators
  do. A difference above the tolerance of the warehouse has to be counted again before the count can be posted. **Stock counts > Stock
  accuracy** shows how often the stock was right, by class, month and product. Goods that move after a line was counted are no longer
  overwritten when the count is posted.
- Inventory: **planned stock counts** (ADR 0157). **Stock counts > Planned counts** divides the products of a warehouse into classes A, B and C
  by the value of what was used, and sets how often each class is counted. Every working day the worker makes a count with a part of what is
  due; you can also make one at once, and set the class of a product by hand. Products with serial numbers are not planned.
- Inventory: **stock value**. **Inventory > Stock value** gives what the goods in stock cost, per product and in total, now or at the end of
  a day, and marks products without a cost price. The stock page of a product shows its average cost and what changed it: receipts,
  reversals, prices on supplier invoices and extra costs such as freight. For who may see costs (`inventory.cost`). The stock value of the
  chosen day can be saved as **PDF**, **Excel** or **CSV**, for the accountant.
- Inventory: **filling picking locations** (ADR 0156). Set a minimum and maximum per product and picking location; **Inventory > Fill picking
  locations** lists what is below its minimum and where in storage the goods are. Scan the goods and the picking location to confirm.
  Reservations for orders now take stock from picking locations first, among stock in the same warehouse with
  the same expiry date.
- Inventory: **transfers between warehouses in two steps** (ADR 0155). **Inventory > Transfers between warehouses** lists what is on its way.
  Prepare a transfer, send it, and receive it in the other warehouse, all at once or in parts, by scanning or by hand. What does not arrive
  is sent back or written off. Goods on their way keep their value in the stock and are shown apart, but cannot be sold or used.
- Inventory: **location types and put-away** (ADR 0154). A location is for receiving, storage, picking, packing, shipping or quarantine, and can
  have limits. **Inventory > Put away** lists what stands in receiving and proposes where it goes, by rules per product, product family or
  everything; scan the goods and the place to confirm. Stock in quarantine cannot be reserved, shipped or used.
- Accounting: **files for Intervat** (ADR 0153): the Belgian VAT return, client listing and intra-EU listing as XML files to upload,
  with the button **File for Intervat** at each report. They have not been validated against the official schemas yet.
- Accounting: **the Belgian client listing and intra-EU listing** (ADR 0152), next to the VAT return under **Accounting > Financial reports**.
  Turnover and VAT per Belgian VAT number in a year, and sales per VAT number of another EU country in a month or quarter, with what
  is missing or wrong. On screen and as PDF, Excel or CSV.
- Accounting: **the Belgian VAT return** (ADR 0151). **Accounting > Financial reports > VAT return (Belgium)** gives the amount for every grid of a
  month or quarter, the entries behind it and what to correct first, on screen and as PDF, Excel or CSV. Supplier invoice lines have a
  **kind of purchase**: goods, other goods, services or investment goods. Invoices posted before are included, except the entries of supplier
  invoices that were disputed: the report names those, to add by hand.
- Finance: **reverse charge on purchases** (ADR 0150). A supplier invoice has a VAT regime: domestic, reverse charge in your own
  country, another EU country or outside the EU. For the last three the VAT you owe yourself is booked as due and as deductible.
  New invoices take the regime from the supplier's country; existing invoices stay as they were booked. The VAT mappings under
  **Accounting > Posting** have an account and grids for the VAT due.
- Accounting: **closing a fiscal year** (ADR 0149), for companies that keep their official ledger in TradoCraft. The result goes
  to equity after a preview of what is booked and what is missing. A closed year can be reopened until you lock it or its last month. The new
  page **Accounting > Fiscal years** also adds years and closes months.
- Finance: **landed costs** (ADR 0148). **Spread over receipts** on a line of an approved supplier invoice, such as
  freight or customs duties, makes it part of the value of the goods received, by value, quantity or weight. The average cost
  rises for what is still in stock; the rest is a price difference. You see the shares first and can take it back.
- Tutorial: three chapters that finish the story of the first order: **Delivering and invoicing**,
  **Starting the books** and **Getting paid**, with a simulated bank statement. In all five languages.
- Tutorial: two more chapters, **Paying suppliers** (a checked bank account and an approved payment run)
  and **Reading the figures** (profit and loss, balance sheet, cash flow and aged balances).
- Tutorial: three chapters about daily work: **Barcodes and counting** (a barcode and a stock count with a
  scanner), **The calendar** (a meeting from a ticket, with suggested times and a room) and **Buying at the right price** (supplier prices per quantity and from a date).
- Tutorial: the chapter **A machine of your own**: a fixed asset made from a supplier invoice, and its first month
  of depreciation. In all five languages.
- Tutorial: the chapter **A plan for the money**: a budget with a cost centre, a purchase order that goes over it,
  and a second budget. In all five languages.
- Tutorial: the chapter **What do we need?**: a big order, and what the planning proposes to build, to buy and to
  move. In all five languages. The page **Planning proposals** shows whole quantities without decimals,
  and opening its address directly (or reloading it) no longer leads to another page.
- Budgets: approving a budget right after changing it is no longer refused with "changed by someone else": the buttons
  wait until the changed budget has been read again.
- Tutorial: the chapter **A conveyor comes back**: a parcel, the repair it belongs to, the workshop and the way back.
  In all five languages.
- Tutorial: the chapter **Tom goes to Brightwheel**: a job at the customer, its time and parts, the signature and the
  report. In all five languages.
- Tutorial: the chapter **Saying sorry with a credit note**: credit a part of a paid invoice, and see what the customer
  still has to get. In all five languages.
- Tutorial: the chapter **How did the year go?**: add the next fiscal year, make TradoCraft the official ledger and see what closing
  the year will do. In all five languages.
- Tutorial: the chapter **What did it really cost?**: spread the bill for the transport over the goods it brought,
  and see the new cost price under **Stock value**. In all five languages.
- Tutorial: the chapter **Where do the goods go?**: a receiving location, a rack and a put-away rule for the motors, which then
  arrive and are put away by scanning. In all five languages.
- Tutorial: the chapter **The shelf is almost empty**: a picking location close to production with a minimum and a maximum, filled from
  the rack by scanning. In all five languages.
- Tutorial: the chapter **On its way**: a transfer of motors to the other warehouse, seen on its way and received in two parts. In all
  five languages.
- Tutorial: the chapter **Count a little every day**: planned counts with classes A, B and C, a wrong number that is counted a second time, and
  how accurate the stock is. In all five languages.
- Tutorial: the chapter **Call back a bad lot**: block a lot that turns out to be bad, trace it to the customers who have it, and reach them with a
  recall. In all five languages.
- Tutorial: the chapter **Look ahead**: plan for what you expect to sell, around the week in which a supplier is closed, and let the planning run by
  itself every working day. In all five languages.
- Tutorial: the chapter **Benches and work steps**: add two work centres, say in which steps a conveyor is built, see what that work costs, and
  compare the planned minutes with the real ones. In all five languages.
- Tutorial: the chapter **A full bench**: see on the work-centre board that a bench has too much work for one day, find a free slot on the other
  bench, and decide what is done first. In all five languages.
- Tutorial: the chapter **Will they buy?**: follow a possible sale on the board, from the first idea, a call and a quotation to a yes, and write
  down why another one was lost. In all five languages.
- **Put away** and **Fill picking locations** no longer say for a moment that there are no warehouses while they load.
- Tutorial: the chapter **What do we owe the taxman?**: the Belgian VAT return and client listing, filled by the invoices of the
  story. The machine of chapter 24 now gets **Investment goods** as its kind of purchase. In all five languages.
- Tutorial: the chapter **Picking, packing and shipping**, with its own demo data: one button prepares a small
  warehouse, its stock and two orders to pick in one walk. In all five languages.
- Accounting: a **Set up accounting** button under Posting for a company that has no accounts yet
  (`POST /accounting/setup` had no screen). Accounting is now listed under **Back office** in the
  application switcher.
- Accounting: a **general ledger** (ADR 0123, ADR 0127; phase L1), in a new module
  `accounting` with the permissions `accounting.read`, `accounting.write`, `accounting.post` and
  `accounting.admin` and a new role `accountant`. It has a chart of accounts, fiscal years with monthly
  periods that can be closed, reopened and locked, a lock date, and journals that number posted
  entries per year without gaps. Entries are drafts until posted, and then never change; a
  correction is a reversal. Lines can carry a document currency with its rate, a partner, tax tags,
  a due date and one value per analytic dimension (cost centre, project, division and dimensions a
  company adds), and a dimension can be required per account or account kind. It also offers the
  trial balance, an analytic report, the account ledger with running balance, an integrity check
  and rebuild of the balances, and `POST /accounting/setup` with a generic chart of accounts and
  journals. Other modules can post through an idempotent API.
- Accounting screens in the app: a new **Accounting** section (permission `accounting.read`) with
  the journal entries, the chart of accounts and the journals; an entry editor for drafts that is
  driven from the keyboard and shows the balance as it is typed, then posts or deletes the draft,
  and reverses a posted entry; and the account ledger with the running balance, from which each
  line opens its entry and, where the app has a screen for it, its source document. In all five
  languages.
- Inventory: stock is valued at **weighted average cost** per company and product (ADR 0019, ADR 0123
  phase L1b). Every move stores its value in the company currency; receipts with a cost update the
  average, issues, shipments, scrap and consumption are booked at it, and transfers leave it alone.
  Reversals copy the original cost and a cost adjustment keeps the average unchanged; value left
  over when stock reaches zero is cleared.
- Inventory: production output is booked at the average cost of the components consumed and
  scrapped plus the operation minutes at the work centres' rates.
- Inventory: an approved supplier invoice whose price differs from the purchase order revalues the
  stock still on hand (what is left of the order line's receipts, shared by the invoices that bill
  them); the share already issued is kept as a price difference. Disputing the invoice reverses it.
- Inventory: exchange rates per currency and date (`/exchange-rates`, and the import entity
  `exchange_rates`). A receipt at a cost in another currency is converted at the rate of its date
  and refused (422) when there is none.
- Accounting: **automatic posting** (ADR 0129; phase L2, first part). A company switch
  `automatic_posting` in the accounting settings, off by default, makes documents post to the ledger
  in the same transaction. Account mappings give each posting role an account for the company,
  overridden per product family or product, and tax mappings give per VAT regime and rate the VAT
  account, tax code and tax grid tags (`/accounting/posting-roles`, `/accounting/account-mappings`,
  `/accounting/tax-mappings`). `POST /accounting/setup` now also adds work in progress, scrap and
  service parts accounts, maps every role and adds the VAT rates of the company's country. A posted
  customer invoice debits the receivable and credits revenue and VAT in the sales journal; a credit
  note does the opposite. A missing mapping refuses the posting (422) and names what to add.
  A goods receipt debits stock per product account and credits goods received not invoiced, with
  the supplier as partner, in the stock journal, at the value of its stock moves rounded to cents.
  An approved supplier invoice credits the payable and debits VAT receivable, clears goods
  received not invoiced per order line from the oldest receipts on (invoices that bill a line in
  parts clear it in full), and books the price difference to stock for what is still on hand and
  to the price difference account for the rest; free lines go to purchase expense, and receipts
  that did not post go to stock. A dispute posts the opposite of the approval entry, also with the
  switch off, and nothing after a manual reversal. A settings change keeps the fields it leaves
  out.
  Stock moves post too, one entry per document in the stock journal: a shipment to cost of goods
  sold, a production order through work in progress (its labour credited to the new
  `production_labour` role, account 5500), a count or correction to stock adjustments, scrap to
  scrap, repair use to service cost; a reversal posts the opposite to the accounts the move was posted to (with its supplier) when the
  move was posted, and
  cost adjustments and rounding go to price differences.
  A **backfill** (`POST /accounting/backfill`, `accounting.admin`, with a dry run) posts what was
  booked while the switch was off, each document on its own date, in one transaction that names the
  document that blocks it; the opening values of the stock and the stock opening balances post
  against the new `opening_balance` role (account 3900), and an opening balance import posts once
  the switch is on. Revaluations booked on invoice lines that were replaced since post in one
  entry. An entry a stock reversal took back in part can no longer be reversed by hand.
  An **export** (`POST /accounting/exports`, `accounting.post`) writes the posted entries not
  exported yet as CSV (a row per line) or as a generic accounting XML, optionally for some journals
  and a range of dates, with the partner's code, name and VAT number; each entry is exported once,
  and every export keeps its file to download again.
- Accounting screens: a **Posting** segment with the automatic posting switch, the account of each
  posting role and its overrides per product family or product, and the tax mappings. Entries of
  goods receipts, delivery notes, production orders, stock counts, customer invoices and credit
  notes open their document. A button posts earlier documents after showing what would be
  posted. An **Exports** segment shows what the next export takes, makes it as CSV or XML and
  lists the earlier exports to download again. In all five languages.
- Accounting: **reconciliation, open items and payments** (ADR 0135; phase L3).
  `POST /accounting/reconciliations` matches lines of one reconcilable account and partner, in
  part or in full, the oldest due first; foreign lines match by their foreign amounts and an
  exchange difference entry books what the rates left (new roles `exchange_gain` and
  `exchange_loss`). A reconciliation can be undone; a reconciled entry is not reversed, and a
  reversal is matched with its entry (also for the reversals made before). `GET
  /accounting/open-items` lists what is still open with the partner, and `POST
  /accounting/payments` registers a customer receipt or supplier payment in a bank or cash
  journal and reconciles it with the items it settles, with an optional early-payment discount
  (new roles `discount_granted` and `discount_received`, accounts 6050 and 4960). An **Open
  items** segment selects items of one partner to reconcile them or register their payment. In
  all five languages.
- Accounting: the **payment state** of invoices follows from reconciliation (ADR 0135; phase L3).
  Supplier invoices and customer invoices and credit notes carry `amount_due` and
  `payment_state` (`not_paid`, `partial`, `paid`; null while not in the ledger), and their lists
  filter on `payment_state`. A customer credit note is matched with the invoice it credits, and a
  withdrawn supplier invoice approval with its withdrawal (also for those posted before). A credit
  note is booked on its invoice's receivable (unless that account was deactivated), and a payment on
  the account of the invoices and credit notes it settles, so a changed mapping does not keep them
  from being matched; the backfill matches pairs left open. The
  screens show the state and the amount due. In all five languages.
- Finance: **supplier credit notes** (ADR 0135, decision 12; phase L3). A credit note credits lines
  of an approved supplier invoice (`POST /supplier-invoices/{id}/credit-notes`), may not credit
  more than a line billed, and posts against the invoice's payable, VAT and the price difference
  or purchase expense, matched with the invoice. Supplier invoices carry `kind`,
  `credited_invoice_id` and `credited_invoice_number`, their lines `credited_line_id`, and the
  list filters on `kind` and `credited_invoice_id`. An invoice with approved credit notes cannot
  be disputed until they are. The app registers credit notes from an approved invoice. In all five
  languages.
- Accounting: **aged balances** (ADR 0140, phase L3g): what customers owe and what is owed to
  suppliers at the end of any day, by days overdue, equal to the trial balance of that day
  (`GET /accounting/aged-balances`). **Customer statements** as PDF and by mail in the customer's
  language, with a new template `customer_statement.typ`. **Revaluation** of open items in a foreign
  currency at the rates of a day, reversed the day after, on the new posting roles
  `unrealised_exchange_gain` and `unrealised_exchange_loss`, which start on the accounts of the
  existing exchange roles.
- Accounting: **financial reports** (ADR 0141, first part of phase L6): a profit and loss account and
  a balance sheet for whole periods, next to last year, the periods before, every period, or every
  value of an analytic dimension, with the ledger behind each account. Their lines come from layouts,
  which a company can add through the API. VAT by grid lists what was booked with each tag and what
  is on a VAT account without one. These, the trial balance, the general ledger and the journals can
  be downloaded as PDF, Excel and CSV (new document template `financial_report.typ`).
- Accounting: a **cash flow statement** by the indirect method, financial reports in the **scheduled
  mails** (PDF, CSV or Excel, over the last fiscal period that has ended, its year so far, or the last
  year), and the object **Ledger entries** in the report builder (ADR 0142, second part of phase L6).
- Accounting: **fixed assets and depreciation** (ADR 0143, first part of phase L4). Categories give an
  asset its accounts, method and useful life. An asset is added by hand or from a line of an approved
  supplier invoice, and activating it moves its value to the asset account. Depreciation is
  straight-line or by declining balance, and is posted per asset and month, by hand or every month by
  the worker (`automatic_depreciation` in the accounting settings). The app has a new page **Accounting >
  Fixed assets**.
- Accounting: **sale and disposal of fixed assets** (ADR 0145, second part of phase L4). An asset that
  is sold or thrown away is depreciated up to that day and taken out of the books with its profit or
  loss, and that can be undone. A new report, the **depreciation table**, lists per asset the cost, the
  depreciation and the book value over a year, as a PDF, Excel or CSV file or by e-mail. The cash flow
  statement shows what sold assets brought in under the investing activities.
- Accounting: **budgets** (ADR 0146, first part of phase L5). A budget belongs to a fiscal year and has
  amounts per period on income and expense accounts, optionally per cost centre, project or division. It is
  filled in by hand, copied from another budget or imported (`budget_lines`), and no longer changes once
  approved. The new report **Budget against actual** compares it with what was booked, on the screen, as a PDF, Excel or
  CSV file or by e-mail. The ledger of an account can be limited to one analytic value.
- Accounting: a **cost centre, project or other analytic account on purchase orders and supplier invoice
  lines** (ADR 0147, second part of phase L5). Invoice lines take those of the order, and the expenses are
  booked on them. A draft order that goes over the budget of its cost centre or project says so, and
  approving it asks for a confirmation. The new report **Budget with orders** shows per value the budget, the
  expenses, the goods received and still to come, and what is left. Cost centres and projects are added
  under **Accounting > Cost centres**, which had no screen. Approving a budget
  (`POST /accounting/budgets/{id}/approve`) and taking it back to draft now need its `version`.
- Finance: **supplier payment runs** (ADR 0135, decision 14; phase L3). Supplier bank accounts
  (`/finance/suppliers/{id}/bank-account`) are paid only once a second person confirmed them. A
  payment run (`/finance/payment-runs`) pays the approved supplier invoices due by a date, less
  their open credit notes, with one transfer per supplier; a second person approves it, its SEPA
  credit transfer file (`pain.001.001.03`, checked against the ISO 20022 schemas in CI) is made
  once and only in a live environment, and the statement movement of the batch (proposed with the
  run on the *Bank* screen), or a date entered by hand, books it. A transfer the bank
  rejected is taken out and its invoices are open again. Supplier invoices take a payment
  reference (`remittance_reference`) and have the payment state `in_payment` while in a run; a
  finance setting lets one person pay alone. New permissions `payments.write` and
  `payments.approve`. The app has *Payment runs* and *Supplier bank accounts* in the Finance
  section. In all five languages.
- Inventory: stock valuation at a date (`GET /inventory/valuation`), and the integrity check and
  rebuild also cover the cost projection.
- Import: opening balances (stock, lot and serial) take an optional `unit_cost` column; the default
  is the standard cost of the product.
- Import: a column mapped to a per-language field takes any ISO 639-1 language, also one the company has
  not set up.
- Import: a field just created in the bulk dialog for additional fields can be undone.
- Import: a problem in the check can be passed with a button, "Leave this row out" or "Import without
  this value", which adds a rule to the mapping instead of having you edit the file. Stored errors of
  an import job carry `file_column` and `value`.
- Barcodes and scanning (ADR 0125): a product has several barcodes, each optionally for one of its units
  (a box barcode counts 12 pieces); a code of 8, 12, 13 or 14 digits must be a GTIN with a correct check
  digit. Every warehouse location has a code to scan (default `<warehouse>-<location>`).
  `GET /inventory/scan?code=` says what a scanned code is: a product with its unit and quantity, a
  location, lot, serial unit, delivery note, purchase order or goods receipt, and reads GS1-128 and GS1
  DataMatrix codes (GTIN, lot, expiry, serial number, count, SSCC). `POST /inventory/labels` prints Code 128
  and GS1-128 labels for locations, lots, serial units and products on label printers (62 x 29, 57 x 32,
  100 x 50, 100 x 150 mm) or A4 sheets.
- Flutter app: scanning with the camera of a phone or tablet, with USB and Bluetooth scanners and Android
  handhelds in keyboard mode, and with Zebra and Honeywell handhelds that send scans as broadcast intents.
  The product form edits the barcodes; receipts, transfers and counts take scans.
- Electronic invoices (ADR 0132, ADR 0133): a customer invoice or credit note can be downloaded as Peppol
  BIS Billing 3.0 UBL (`GET /customer-invoices/{id}/einvoice/xml`). A draft lists everything that is still
  missing, with buttons to the customer and the settings; `POST /customer-invoices/{id}/refresh-parties`
  takes over corrected details. New: **Finance > E-invoicing** (permission `einvoicing.admin`) with the
  company's Peppol address, the treatment of domestic lines at 0 %, UN/ECE codes per unit, and a switch,
  off by default, that refuses to post an invoice between Belgian businesses while something is missing.
  Customers get a Peppol address and a reference for electronic invoices, also in the import and export.
  In all five languages.
- Sending over Peppol (ADR 0134, [runbook](docs/runbooks/peppol-sending.md)): with a connection to the access point
  Recommand, a posted invoice or credit note is sent by the background worker, by hand or as soon as it is posted
  (`POST /customer-invoices/{id}/einvoice/send`, `/retry`, `/resolve`, `/record-delivery`,
  `/finance/einvoice-settings/connection`). The invoice shows how far it is and what happened, the list shows its
  status with a filter **Needs attention**, and administrators get a mail when one did not arrive. A lost answer is
  looked up before anything is sent again. Off until a company sets up a connection; outside a live environment only
  test accounts are used, with `ALLOW_EINVOICES_IN_NON_LIVE=1`. Not yet tried against the real provider: start with
  the trial in the runbook.
- Bank statements (ADR 0139, phase L3d): import CODA and CAMT.053 files on the new **Bank** screen of Accounting.
  Each movement gets a proposal from the payment reference, the invoice number or the account of the payer, which a
  person confirms; a movement can also be split over invoices and accounts, linked to a payment that was registered
  before, and undone. New endpoints under `/accounting/bank-accounts`, `/accounting/bank-statements` and
  `/accounting/bank-lines`.
- Payment reference on customer invoices (phase L3b): posting gives an invoice a structured communication (Belgian
  seller and customer) or an ISO 11649 `RF` reference, printed on the PDF with the company's IBAN and written in the
  electronic invoice. The IBAN is entered under **Finance > E-invoicing**. An own copy of `customer_invoice.typ` prints
  them only after taking over the new block.
- Warehouse: **pick, pack and ship** (ADR 0144; phase WH3). Pick lists over several delivery notes, chosen by
  carrier, date, warehouse and zone and sorted by the pick order that locations now have; picks are
  confirmed by scanning the location, the goods and the quantity, or by hand. A short pick records why and is
  back-ordered or taken from another place. Packages with type, weight, size and SSCC (scanned, or made
  from the GS1 company prefix in the delivery settings), with packing slips and package labels as PDF.
  The tracking number can be scanned when shipping. In the app: **Pick lists** under Deliveries, and
  **Pack** on a delivery note.

### Changed
- **Breaking** Uploaded files are spread over folders by the end of their id, not by its start, which put weeks of uploads in one folder. Files
  stored before have to move once. Stop TradoCraft, make a backup and run this in the storage folder:
  `find . -path './.*' -prune -o -type f -print | while read -r f; do n=${f##*/}; h=${n//-/}; d=${h:28:2}/${h:30:2}; mkdir -p "$d"; mv -n "$f" "$d/"; done`
- The file of a deleted picture is removed by the hourly cleanup instead of at once, so a backup that is running never misses it.
- Custom reports in the API: `GET /custom-reports/catalog`, running and exporting take an optional `language` (en, nl, fr, de or es). Without it
  the names and headings are in the language of the company; they were always English. The keys of the columns stay the same.
  Scheduled mails follow the language of the company too, so the headings in their CSV files change. In English the heading
  of the record counter is now "Number of records" instead of "Count of Number of records".
- **Breaking:** quotations, purchase orders and supplier invoices are refused (422) when they need a VAT rate that nobody has set for the
  country and date; they silently took 0 %. An administrator adds the rate, or the line gives one.
- **Breaking:** reversing a shipment or scrapping of a serial unit is refused (409) once the unit moved again; only its latest
  move can be reversed. The unit showed as in stock while the customer had it.
- The lines of a delivery note cannot be changed while it is on an open pick list or has packages, and it does not
  ship with open picks or half packed (ADR 0144). Notes without either work as before.
- Negative numbers in CSV exports are no longer written with an apostrophe in front, so a spreadsheet
  reads them as numbers. Text that starts like a formula still gets one.
- **Breaking:** the supplier invoice `paid` status, `paid_at`, `payment_reference`,
  `POST /supplier-invoices/{id}/mark-paid` and `MarkPaidInput` are removed (ADR 0123 decision 7,
  ADR 0135): invoices marked paid become `approved`, and whether an invoice is paid is its
  `payment_state`. Register payments on the Open items screen. A supplier invoice with payments
  matched to its approval is not disputed (409) until they are undone. The purchasing tutorial no
  longer has its payment step.
- **Breaking:** approving a supplier invoice is refused (409) when it would bill more of an order line
  than has been received, counting the other approved invoices; an `override_reason` no
  longer covers that. Approve once the goods are in, or correct the quantities. Every approved invoice then revalues
  all of its units; the share still in stock is measured when it is approved.
- Inventory: a move without a cost of its own is booked at the average cost of the product instead
  of its standard cost; moves out of stock and transfers are always booked at the average.
- **Breaking:** `Product.barcode` is replaced by `Product.barcodes` (code and unit), and `ProductInput.barcode`
  by `ProductInput.barcodes` (replaces the list when given). `ProductStock.barcode` is now `barcodes`. The
  `barcode` column of the products import and export is the main barcode. The database column
  `products.barcode` is removed: the migration moves its values to `inventory.product_barcodes`.
  It stops before changing anything, naming the products, when one GTIN is on several products or a
  barcode holds control characters: correct those barcodes and run the migrations again.
- Import: the key and label proposed for a new additional field leave out Salesforce endings such as `__c`.
- Import: "Ignore" is bold in the field list.
- Import: a language written as a locale code, such as `nl_BE` or `en_US`, is read as `nl` or `en` for
  customers, contacts and tickets.
- Import: Salesforce endings such as `__c` are ignored when file columns are recognized, so
  `title_pricelist_de__c` suggests the German field.

### Fixed
- Helpdesk: a ticket that stays open in a tab shows a suggested article as soon as you publish or change it, and the list of tickets looks for new mail
  when you come back to it.
- Payment runs: a supplier with a payment that is not matched with an invoice yet is left out and named, so an invoice that was already paid is
  not paid again. Match the payment on the open items first; book an advance on its own account.
- Payment runs: the supplier's bank account is checked again when the file is made and downloaded, not only at the approval.
- Payment runs: a file is no longer given out when its run is cancelled, a transfer was taken out after the file was made, or one of its invoices
  was paid otherwise meanwhile. Taking a transfer out then asks for the confirmation that the bank rejected it (`bank_rejected` in the API).
- Payment runs: **Undo the booking** takes a run that was booked by hand back. Its entry can no longer be reversed in the ledger alone, which
  left the run executed while its invoices could be paid again.
- Quotations: a line whose favorite was deleted while the quotation was open is saved without that link, instead of refusing the whole save.
- Quotations: saving one in the web interface keeps its sections, comments, options and percentage prices, and works when it has a shipping
  line. The web interface and the app keep the language of a remark and the link to a favourite.
- Web UI: helpdesk rules can apply a checklist and make a ticket internal.
- Stopping the API no longer waits for users who have a record open.
- Sign-in: when the identity provider does not answer for a moment, users get "try again" (503) and are no longer signed out.
- Sign-in: changing the audience or removing an algorithm of the last identity provider, or of your own, asks for a confirmation. The runbook
  tells how to repair a wrong setting.
- Users: a service account no longer counts as the last administrator, and an invitation to an address like `jan@@acme.be` is refused.
- VAT: Finland has 13.5 % and Lithuania 12 % since 1 January 2026, and a rate with more than 2 decimals is refused.
- VAT numbers: VIES no longer calls a Belgian number without its leading 0 invalid.
- Import: a date formula that points at an empty cell is an error and no longer a date in 1899, and rows without any value are skipped.
- Products: an iPhone photo (HEIC) or AVIF picture is refused and no longer stored as a video.
- Customer portal: a customer can have at most 30 files waiting on a ticket, 50 photos on a repair and five open priority requests on an
  order, with texts of at most 2,000 characters. Files that are never sent are removed after a day.
- Customer portal: a slow database statement is stopped when its request times out, a knowledge base page has at most 30 entries, and the
  portal's database role can no longer read waiting e-mails or change who a contact works for.
- Helpdesk: a merged ticket can no longer be answered or changed; the message names the ticket to continue in. Tickets merged into it earlier
  and the people who watch it move along.
- Helpdesk: the time a ticket was closed no longer counts for its deadline, so a ticket reopened after weeks is not overdue at once.
- Helpdesk: assigning a ticket somebody else changed in the meantime is refused, and other open screens see a new assignment at once.
- Helpdesk: colleagues who left the company get no more deadline e-mails, a rule that names one no longer hides the ticket from the rules
  after it, and an escalation by a team's only lead reaches the team or the administrators.
- Helpdesk: who gets a ticket through a rule, a split or a quotation follows it, and so hears about new messages.
- Helpdesk: an e-mail with a ticket number in its subject only joins that ticket when the sender has to do with it. Anyone could guess a
  number and write into the conversation the customer reads in the portal. A stranger who names a quotation is no longer linked to it.
- Helpdesk: e-mails with text, a picture and text again keep all their text and the picture. The original of an e-mail can be downloaded
  (`GET /tickets/{id}/articles/{article_id}/original`).
- Helpdesk: an e-mail that cannot be read no longer holds up the others of an IMAP mailbox, and the mailbox page says what was skipped.
- Helpdesk: an address gets at most ten automatic e-mails of rules in an hour, robots get no satisfaction survey, and an out-of-office
  reply no longer reopens a closed ticket.
- Customer portal: a ticket is saved again when the "ticket received" e-mail uses a prepared answer. The customer got an error and the
  ticket was lost. E-mails of automation rules that use a prepared answer are sent for portal tickets too.
- Customer portal: what a customer writes is kept when an automation rule makes the ticket internal. The customer got an error and the
  message was lost.
- E-mail: a mail server that accepts the connection and then stays silent no longer stops the worker.
- Helpdesk: an e-mail made to be slow to read can no longer hold up a mailbox.
- Microsoft 365 mailboxes: a company that enters the application of another company without its secret can no longer use that company's
  sign-in.
- E-mail: a mailbox that cannot send no longer holds up the e-mail of the other mailboxes and companies. Each failure stopped all sending
  until the next round, so a portal login link could arrive after it had expired. Mail merges are now sent after all other e-mail.
- Customer portal: a ticket is saved again when an automation rule adds a checklist to it. The portal's database role lacked the rights for
  that, so the customer got an error and the ticket was lost.
- Web UI: **Receive goods** proposes the receiving location when there is exactly one, as the app does. It took the first location, so the
  goods did not show under **Put away**.
- Web UI: a step of a transfer between warehouses can no longer be confirmed while the page is busy. The window closed, but nothing was
  booked and the reason that was typed was gone.
- **Opportunities**, and the page of one opportunity, show the stages and amounts as they are now when you come back from a quotation or
  another tab. Until now the old ones stayed until you reloaded.
- The page of an opportunity no longer becomes slow when many products are listed as not suitable.
- With many records open in tabs, the app in the browser no longer waits seconds for every answer. Each open tab kept a connection to listen
  for changes by colleagues, and a browser opens only a few; now only the page on screen listens, and a page checks for changes when you come
  back to it.
- Web UI: saving a draft quotation works out the VAT rate of its lines again. The form sent the old rate back, so a line stayed at 0 % when
  the purpose or VAT regime changed from reverse charge to a normal sale. Saving also keeps the linked opportunity and the building year.
- Import: keeping only the first or last row of a repeated key no longer drops rows that differ in an optional key column. Supplier prices
  for another minimum quantity, budget lines of another cost centre and supplier products found by another kind of code were left out.
  Two rows that name the same record in different ways, such as an empty minimum quantity and the minimum order itself, are now reported
  as an error instead of one being dropped.
- Web UI: buttons that could never be clicked work again. Among them are **Save Order**, **Confirm Cancel** and **Set Priority** on an order,
  adding a closure or rebate to a customer, adding helpdesk mailboxes, templates and rules, and **Next** under most lists.
- Inventory: reversing a shipment booked on an order line makes that quantity reservable for the line again.
- Inventory: sending a receipt again whose unit cost has more than four decimals no longer fails as a different move, and a quantity too large to
  convert to the stock unit is refused with a message.
- Saving a draft quotation in the app no longer removes the delivery dates of its lines, and the server accepts the dates of supplier closures and lines as the
  app sends them.
- Inventory: **putting goods away** never books the same goods twice any more when the place is scanned twice, or when the page is left after a
  move that got no answer: that move is sent again first.
- Customers shared by several companies: a company that has no terms for a customer yet gets the VAT regime that follows from its own
  country. It took over the regime of the other company, so domestic sales could go out without VAT. An import refuses another regime
  for such a customer unless it also gives a price zone.
- Calendar: a meeting planned from a ticket shows when you go back to the calendar. It could stay away until the calendar was loaded again.
- Accounting: adding a fiscal year in the app no longer fails with "Server error 422".
- Price zones: storing the prices proposed from supplier prices no longer fails with that error either.
- App: a new purchase order takes the supplier's price for the quantity ordered, with its quantity breaks
  (ADR 0112). It always took the price of the minimum order quantity.
- A new database could not be set up: two migrations had the same number. A test database that already has the
  asset disposals under their old number has to be made again.
- VAT rates: a temporary rate that closes the previous one no longer leaves the time after it without a rate; the previous rate comes back
  the next day. A new rate that starts the same day as the one it closes replaces it.
- Scan fields in a browser with the accessibility tree on (a screen reader) take every scan; some were lost after the first ones.

## [0.8.0] - 2026-12-18

### Added
- Interactive sign-in in the app (ADR 0053): on Linux, Windows and Android the login page offers
  "Sign in with <provider>" for each identity provider the server has a client id for. The browser
  opens the provider's page; the app waits, with Cancel and Copy link, and renews the token itself
  afterwards. A session the provider ended signs that environment out with "Your sign-in has
  ended". Signing out also ends the provider session. Pasted tokens and development sign-in stay.
- Supplier catalogues (ADR 0112): list prices of a supplier product are dated price sets with quantity
  breaks (`GET`/`PUT /suppliers/{id}/products/{product_id}/prices`, `DELETE .../prices/{valid_from}`), and
  `GET .../price` answers what a quantity costs on a date, before and after the supplier's discount.
- Suppliers have a `discount_percent`; supplier products have an order multiple, a link to the supplier's
  page, and the flags `price_on_request`, `price_is_indicative` and `non_discountable`.
- Imports `supplier_products` and `supplier_prices`. Both can name a product by the supplier's own code
  (`product_code_type` = `supplier`). The `suppliers` import has a `discount_percent` column.
- Zone prices from supplier prices (ADR 0112): per price zone an administrator sets the percentage added
  to the net price of each product's preferred supplier, for every supplier or per supplier
  (`GET`/`PUT /price-zones/{id}/supplier-markups`). `GET /price-zones/{id}/supplier-price-proposal` shows
  the resulting zone prices and `POST` stores them as dated zone prices. Web app and Flutter app:
  **Admin**, **Price zones**, **Supplier markups**. A markup can also be set per product family, for
  every supplier or for one (`families`); a family's markup comes before a supplier's.
- Supplier price screens (ADR 0112): in the Flutter app and the web app a supplier product shows its dated
  price sets with quantity breaks and the set in effect; new sets are added and planned ones edited or
  deleted. The supplier product form has the order multiple, the link and the three price flags.
- Product attributes are columns of the `products` import and export (ADR 0112): `attr_<key>` for every
  attribute definition of scope `product`, read as the definition says (a range as `min..max`). The mapping
  screens of the web app and the Flutter app offer each defined attribute as a field. For this an import
  entity can have keyed column families, and `GET /imports/entities` lists their keys (`families`).
- Supply terms in configurators (ADR 0112): formulas and product filters read who supplies a product and
  on which terms, `product(code).supply.lead_time_days`, `p.supply.moq`, and `product(code).suppliers` for
  every supplier. Purchase prices (`list_price`, `net_price`, `currency`) are only there for a definition
  with `"catalog": {"purchase_prices": true}`; storing or activating one needs `purchasing.read` as well as
  `configurator.design`. The builders have a switch for it, and the Flutter formula editor suggests the
  fields of a product and its supply record.
- Configurator formulas (ADR 0034): `let a = ..., b = ...; formula` names parts of a formula,
  `join(list, separator)` writes a list as text, and `label` gives the label of an item in every formula
  (it was empty outside outputs and validations).
- Alternative solutions in configurators (ADR 0113): a definition can list `solutions`, each with a
  condition and a score. Every solution is evaluated with the same inputs (formulas read its id as
  `solution`), the best applicable one is recommended, and the user can choose another, which is saved
  with the configuration and decides the quotation lines. The evaluation lists every solution with its
  lines. The runners show the choice; the Flutter builder edits solutions on its General tab.
- Integrator packs (ADR 0114): `POST /packs/load` takes one JSON document (`tradocraft.pack`) with product
  families, attribute definitions, import mappings and configurator exports and brings the company to that
  state: missing items are created, different ones updated, equal ones left alone, so the same pack can be
  loaded again and again. A load is all or nothing; `dry_run=true` reports what it would do for every item.
  Configurators are installed as the active revision, and one with a draft is refused. `GET /packs` lists
  the loaded packs with their version. Needs `imports.admin` and the permissions of the parts. The app and
  the web UI have a screen for it under Administration, Packs: choosing the file shows what a load would
  do, a button loads it, and the loaded packs are listed. `GET /packs/export` writes the configuration of a
  company out as a pack file (the same screens have a form for it); loading that file back changes nothing.
  Packs also carry price zones (`price_zones`), the markups of a zone on supplier prices (`zone_markups`,
  with suppliers and families by code), site baseline item types (`baseline_item_types`) and match rules
  (`match_rules`); the export writes them too.
- Document templates of a company (ADR 0116): a company can have its own Typst source for each document
  template, kept in the database and used for its documents by the API and the worker without a mounted
  folder or a restart (`GET /document-templates`, `GET`/`PUT`/`DELETE /document-templates/{name}`, permission
  `imports.admin`). A pack carries them in `document_templates`, each with its name and its source as
  lines, and the export writes the company's own templates. The app and the web UI have a screen for it
  under Administration, Document templates: a list of the documents and an editor for the source. A
  mistake in a company's template is reported with Typst's message when a document is made with it.
  **Preview** on that screen (`POST /document-templates/{name}/preview`) makes a PDF of a sample document
  with the source in the editor before anything is stored; the sample data of each document is in
  `crates/documents/samples/`.
- Machine sign-in (ADR 0115): an administrator creates service accounts with roles and gives them access
  keys (`/admin/service-accounts`, section *Service accounts* under Administration in the app and the web UI). A tool sends
  `Authorization: Bearer tcs_…` and acts as that account in its company; the audit trail names the account.
  Access keys are stored as a hash, shown once, expire after 1 to 366 days and can be revoked. Whatever its
  roles, a service account cannot administer users, access keys or identity providers.
- Role `deployer` for service accounts that bring configuration in: it loads packs, imports the product
  catalogue and installs configurators (`imports.admin`, `products.read`, `products.write`,
  `prices.write`, `configurator.design`, `configurator.use`, `purchasing.read`) and has no access to customers, sales,
  stock or the administration. Loading a pack no longer needs an account with the Administrator role.
- An import entity can have optional key columns: part of a record's identity, but not required in a file.
- Administrators can define company-specific fields for customers, contacts, products and suppliers.
  Both apps support editing these fields, and imports and exports carry their values (ADR 0118).
- Customers can have a separate delivery address, website, mobile and fax. Blocking a customer stops
  new sales documents across all companies that share the record (ADR 0120).
- Import mappings can transform values and look up references. Contacts with an external ID can be
  imported without an email address. Portable profiles transfer saved mappings and custom field
  definitions between companies (ADRs 0119, 0121 and 0122).

### Changed
- **Breaking:** `unit_price` of a supplier product is the list price in effect today at the minimum order
  quantity and can be null; `net_unit_price` is that price after the supplier's discount. When writing a
  supplier product `unit_price` is optional; a value that differs from the price in effect starts a price
  today. The database column `purchasing.supplier_products.unit_price` is gone; existing prices became
  price sets that start on the day the entry was made.
- A purchase order made from a planning proposal uses the supplier's price for the proposed quantity,
  after discount. Planning uses the supplier's order multiple when it has one, else the product's.

### Fixed
- Sales documents use the main address when the delivery address contains only a country.
- The web UI keeps focus when editing additional fields and import columns.

### Upgrade notes
- Migration `20270321000001` requires a supplier's country to be a two-letter code. Codes in lower case
  or with spaces are corrected; any other value stops the migration and the API does not start. Before
  upgrading, list the suppliers it cannot correct and fix their country in the app (see
  [Upgrading and verifying releases](docs/wiki/Upgrading-and-Verifying-Releases.md#before-you-upgrade-supplier-countries)).
- The customer portal server can sign in as its own database role. Create it once with
  `CREATE ROLE tradocraft_portal LOGIN PASSWORD '...'`, restart the API, which grants it the portal's
  rights after every migration, and set `PORTAL_DATABASE_URL` to it (see the
  [customer portal runbook](docs/runbooks/customer-portal.md)). Nothing changes until you do; the
  portal server then warns at start that it connects with full rights.
- Web UI users sign in once more after the upgrade, and again in a new tab or window, including one a
  3CX call pop opens (the call page returns to the caller after sign-in). A tab the web UI itself
  opens starts with a copy of the session.

### Security
- The web UI serves the 3D viewer of product media (model-viewer 4.1.0) itself instead of loading it
  from `cdn.jsdelivr.net`, and its Content-Security-Policy no longer allows scripts from there: only
  from the web UI's own origin. The file is unchanged and still checked against its pinned hash.
- The web UI keeps the signed-in session in the browser tab's `sessionStorage` instead of
  `localStorage`: each tab has its own copy (a tab the web UI opens starts with a copy of the
  opener's, after which they are independent), and it does not outlive the browser session
  (the browser may still bring it back when it reopens a closed tab or restores the last session;
  signing out removes it). A copy left in `localStorage` by an earlier version is deleted at start.
- The portal database role may use only the tables the customer portal, public knowledge base,
  surveys and unsubscribe links touch: no finance, purchasing, pricing, quotations or staff
  sign-in settings (ADR 0110). The portal server refuses to start with the role before the API has
  granted it.
- A customer portal session ends after an hour without activity, as well as after 24 hours. The
  portal then shows the login page with a note that the session ended.
- A customer can sign out everywhere from their portal profile: every open session of that contact
  ends, on every device. The audit trail records it with the number of sessions ended.
- Signing out of the app or the web UI revokes the staff token on the server, so a copy of it left
  behind stops working before it expires (ADR 0111). The audit trail records the sign-out.
- Staff can sign out everywhere: **Sign out everywhere** in the app's profile menu and the web UI's
  top bar (`DELETE /api/v1/me/sessions`) ends every token of that person issued until then, on
  every device, and ends their open live-update streams (ADR 0117). The session at the identity
  provider is not ended. The audit trail records it.

## [0.7.0] - 2026-12-07

### Added
- Calendar tab in the web app's supplier drawer: choose the weekdays on which orders are placed with a
  supplier and add or remove supplier closure periods (ADR 0105).

### Changed
- **Breaking:** the worker no longer starts with `IMAP_TLS=false`, or with `SMTP_SECURITY=none` and a
  login, unless the mail server is on the same machine.
- Base and database images are pinned by digest; the web image has a health check.
- **Breaking:** the packaged Compose file moves from PostgreSQL 16 to 19.0, and both Compose files mount the
  database volume at `/var/lib/postgresql`. A `pgdata` volume made by an earlier version must be dumped and
  restored, or recreated.
- **Breaking:** the web container runs nginx unprivileged and listens on port 8080 inside the container.
  In the release Compose file the `api`, `portal-api`, `worker` and `web` services drop all capabilities
  and cannot gain new privileges.
- **Breaking:** in a live environment `ALLOW_INSECURE_IDP_URLS=true` and `PORTAL_ALLOWED_ORIGINS=*` are
  refused, the API documentation is off unless `API_ENABLE_DOCS=true`, and the environment endpoint no
  longer names the database or version.
- Public, portal, sign-in and setup routes of the API are rate limited per client address; the API and the
  MCP service time out slow requests and send security headers.
- **Breaking:** `GET /api/v1/users` no longer returns e-mail addresses or roles, only `id`,
  `display_name` and `technician`. Administrators find the rest under `/api/v1/admin/users`. The assignee
  list of a to-do in the web app shows names only.

### Fixed
- A failed report PDF no longer returns the renderer's output to the user.
- Incoming mail is matched to a customer by the sender's exact domain.
- Neither Compose file could start its PostgreSQL 19 database.
- The Docker backup, verification and restore instructions work with the packaged Compose file, and the
  backup includes uploaded files.

### Security
- The list of colleagues that every member can read no longer shows their e-mail addresses and roles.
- An upload can no longer take over an existing file of another record or module through its `client_id`.
- Product media, repair and field service photos and staff knowledge base images are sent with a
  sandboxing content security policy, and SVG checks are stricter.
- Identity provider keys: a refresh no longer blocks requests with a cached key, and keys not meant for
  signing are ignored.
- Portal sign-in links: the per-contact limit holds for simultaneous requests, and the rate limiter's
  memory is capped.
- IMAP polling has timeouts, a cap per poll and a message size limit.

### Upgrade notes
- No database migrations are added.
- Use the `docker-compose.yml` of this release. The one of v0.6.0 does not fit the 0.7.0 `web` image.
- **A packaged Compose installation with data to keep must move it from PostgreSQL 16 to 19.** Take a
  [backup](docs/runbooks/backup-and-restore.md) of your files too. With the old `docker-compose.yml`:

  ```bash
  docker compose stop api portal-api worker web
  docker compose exec -T db pg_dump -U tradocraft -Fc tradocraft > tradocraft-pg16.dump
  docker compose exec -T db pg_restore --list < tradocraft-pg16.dump > /dev/null && echo "dump readable"
  docker compose down                      # without -v: the file and outbox volumes stay
  docker volume ls | grep pgdata           # find the name, normally <folder>_pgdata
  docker volume rm tradocraft_pgdata       # deletes the old database; only after "dump readable"
  ```

  Then put the new `docker-compose.yml` in the same folder, set `TRADOCRAFT_VERSION=0.7.0` if your `.env`
  names a version, and:

  ```bash
  docker compose up -d --wait db
  docker compose exec -T db pg_restore -U tradocraft -d tradocraft --exit-on-error < tradocraft-pg16.dump
  docker compose up -d
  ```

  An installation with nothing to keep only needs the old `pgdata` volume removed.
- The packaged Compose file uses a network with the fixed range `172.30.0.0/24`. If that range is taken on
  your host, change the subnet, the address of `web` and `API_TRUSTED_PROXIES` together.
- A reverse proxy or port mapping of your own that pointed at port 80 of the `web` container must use 8080.
  The published address stays `127.0.0.1:8088`.
- New optional API variables: `API_PUBLIC_RATE_PER_MINUTE`, `API_AUTH_RATE_PER_MINUTE`,
  `API_REQUEST_TIMEOUT_SECONDS`, `API_TRUSTED_PROXIES` and `API_ENABLE_DOCS`
  ([configuration reference](docs/wiki/Configuration-Reference.md)).
- API clients that read `email` or `roles` from `GET /api/v1/users` must use `/api/v1/admin/users`.

## [0.6.0] - 2026-12-06

### Added
- Staff multi-factor authentication enforced through the identity provider: deployments can require
  MFA evidence for selected staff roles in the API and the delegated MCP service
  ([setup guide](docs/runbooks/identity-provider-setup.md#staff-multi-factor-authentication)).
- Material requirements planning: lead times from routing operations and work-centre calendars
  (ADR 0104), supplier order days and closures (ADR 0105; order days and closures are API-only for now), a delivery date per quotation and order
  line (ADR 0107), and reschedule proposals that pull an open purchase or production order in or push
  it out, applied with a status and due-date check (ADR 0106).
- Concurrent-edit protection (D3) on suppliers, products, contacts and opportunities, and accent-insensitive search (D5) on the remaining lists.
- Data import: contacts, suppliers, stock opening balances (untracked, lot-tracked and serial-tracked),
  and, for a cutover from another system, open sales orders, open quotations and open Helpdesk tickets.
- Helpdesk: SLA notices to the customer can use templates; an incoming-call page for phone systems with
  return-to-after-login; ticket bundles show a badge and filter, bundle replies are localized and can
  close selected children, and automation rules can trigger on ticket links; the board filters by
  team, tag and SLA; open tickets refresh when a reply arrives by mail; a `contact_id` ticket filter.
- Reports: product, current-stock and Helpdesk ticket sources.

### Changed
- Signed Android AAB and APK builds now work: the release keystore and signing secrets are provisioned and
  `android-release.yml` verifies the APK is not debug-signed. The Android Gradle Plugin is raised to 9.1.1,
  which Flutter 3.50.0 requires.
- The Rust workspace uses edition 2024.
- The development `docker-compose.yml` moves from PostgreSQL 18.6 to 19.0. An existing development
  `pgdata` volume must be recreated or dumped and restored. The packaged release Compose file stays on
  PostgreSQL 16.
- `purchasing.suppliers` gained `order_weekdays`; supplier import and export include it.

### Fixed
- The web product form no longer clears **Safety stock** and **Order multiple** when a product is saved, and
  shows both fields. Planning (MRP) depends on them.

### Upgrade notes
- Migrations `20270312000003` to `20270314000004` run on start. Most add tables or columns; `20270314000001`
  drops and re-creates the check constraints on `mrp.proposals`, and `20270314000004` adds a `version`
  column and triggers to suppliers, products, contacts and opportunities. Take a backup first.
- Site baseline (P2) remains outside the supported scope; its upgrade path now has regression tests.

## [0.5.1] - 2026-12-01

### Added
- French Helpdesk drafts can be proofread with a self-hosted Grammalecte server
  (`GRAMMALECTE_CHECK_URL`); when set, French uses it instead of LanguageTool. Suggestions and
  squiggles appear live in the Leptos composer, and the check is offered only for French.
- Document library items can be marked customer-shareable. Only published revisions can be shared.
- Users with the customer-billing post permission can record the verified unit conversion of an order line that
  shipped before conversions were frozen (`PUT /delivery/order-lines/{id}/shipment-conversion`),
  with a required note. A recorded conversion cannot be changed, and each recording is audited.
  Delivery note lines report the order quantity and unit.
- Leptos web UI: a mobile layout (off-canvas module drawer below 900 px, single-column forms below
  600 px), visible keyboard focus, reduced-motion support and accessible names for unlabelled
  buttons.

### Changed
- **Breaking (invoicing):** shipping a delivery now freezes the order line's stock unit and the
  ordered quantity converted to it. Customer invoices are drafted from that snapshot, so later edits
  to inventory units no longer change amounts for goods already shipped. The migration backfills
  historical shipments whose order unit equals the stock unit. Older shipments in a different unit
  cannot be invoiced until an operator records the conversion; they fail with
  `shipment_unit_conversion_unknown` instead of guessing.
- Helpdesk notices, SLA notices and rule-generated mails are marked as automatic and are not sent in
  response to automatic messages. Inbound mail carrying `Auto-Submitted`, `X-Auto-Response-Suppress`,
  an empty `Return-Path` or a delivery-status report no longer triggers customer mail from
  automation rules, which prevents mail loops. Outgoing automatic mails carry `Auto-Submitted` and
  `X-Auto-Response-Suppress` headers.
- **Breaking (API client):** the API client (`crates/api-client`) rejects a development identity or
  portal token sent over plain `http` to a non-loopback server, and a base URL with a query or
  fragment. A base path (reverse proxy prefix) is kept. Credentials are redacted in `Debug` output.

### Fixed
- Security: creating an identity provider rechecks the caller's authorization.
- Security: chatter note attachment deletion and to-do reordering are scoped to the active company.
- Helpdesk mail delivery: a library PDF attached to a mail is rechecked as published and
  customer-shareable at send time, and a missing attachment or invalid sender now fails that one
  mail instead of aborting the batch.
- Chatter uploads retry correctly and clean up note attachments that were not saved.
- To-do reordering keeps each item's slot when several share a position, and concurrent moves are
  serialized.
- Helpdesk ticket lists ignore responses from superseded requests, so stale results no longer
  replace the current filter.
- Closed navigation drawer content is no longer reachable by keyboard or screen reader.
- Leptos web UI: 21 CSS classes that were used in markup without rules are now defined; the light
  theme outline colour reaches a 4.5:1 contrast ratio.

### Upgrade notes
- Four additive migrations run on start (shipment unit snapshot, customer-shareable documents,
  automatic-mail flags, to-do ordering ties). Take a backup first
  ([runbook](docs/runbooks/backup-and-restore.md)).
- New optional variable `GRAMMALECTE_CHECK_URL`; see `.env.example`.

## [0.5.0] - 2026-11-30

### Added
- Leptos workflows for purchasing, inventory, finance, CRM, production, repairs, field service,
  planning, the product configurator, and custom reports with schedules.
- Expanded Leptos customer, quotation, order, Helpdesk, and Knowledge Base tools, plus standalone
  customer portal workflows.
- Ticket-linked To-dos, colleague handover, and shared ticket checklists with progress counts.
- Optional self-hosted LanguageTool proofreading in Leptos and Flutter Helpdesk composers, plus
  administrator-configured external writing tools.
- Generic import entities, script-driven import previews, a Dart editor under Administration,
  and expanded web import workflows.
- Leptos draft autosave and configurable company content languages.

### Changed
- Open Helpdesk tickets use the main Leptos workspace. Returning to the queue preserves the current
  filters and view. Switching tickets preserves unfinished checklist drafts.

## [0.4.0] - 2026-11-27

### Added
- Leptos web frontend (`crates/web-ui`), served by the API at `/app/` and built in the Docker
  image: Helpdesk (find, create, assign, internal notes, replies with attachments, rendered Standard
  Answers), To-do, staff Knowledge Base, Standard Answers management, Products, Customers, Suppliers,
  Quotations, Orders, Portal and public Knowledge Base slices, and a tutorial overlay. It covers the
  four workflows of the v0.4.0 release gate; the Flutter app remains the full client.
- Leptos Administration area at `/app/admin`: users, modules, company (including the logo), VAT rates,
  price zones, attributes, identity providers, audit trail and the import wizard with job history, each
  section gated by the same permissions as in Flutter. Baseline types and the configurator builder
  stay in Flutter.
- Mail-merge consent ([ADR 0099](docs/adr/0099-mail-merge-opt-out-and-unsubscribe.md)): every customer mailing carries
  an unsubscribe link in the recipient's language that records an opt-out on a public portal page
  without a sign-in. A per-company opt-out register (`/customers/mail-merge/opt-outs`) is managed by
  staff and audited; opted-out addresses are skipped in the preview and confirm refuses if an opt-out
  arrives in between. Confirming a mailing needs a portal address on the company (otherwise 422).
- `tradocraft-api-client`, a WASM-safe Rust API client crate used by the Leptos frontend.
- Playwright specs for the Leptos workflows (`e2e/tests-leptos/`) and wasm-bindgen component tests,
  run in CI.
- Material requirements planning (C2, [ADR 0091](docs/adr/0091-material-requirements-planning.md)):
  runs, proposals and their conversion to draft purchase orders or released production orders;
  safety stock and order multiple on the product; planning proposals page in the Flutter app.
- Work-centre planning board (C3, [ADR 0090](docs/adr/0090-work-centre-planning-board.md)): finite
  loading, dry-run moves with conflicts, a finite re-schedule and a drag-and-drop board.
- Docker `HEALTHCHECK` in the API image (`GET /health`); health checks for the portal server in both
  Compose files.
- Release images are signed with cosign (keyless, GitHub OIDC); the release publishes `SHA256SUMS`
  and its signature bundle. Images are tagged `X.Y.Z` and `X.Y`.
- `docs/RELEASING.md` (versioning policy, release procedure, signature verification) and this file.

### Changed
- **Breaking (configuration):** the staff API refuses to start with `CORS_ALLOWED_ORIGINS=*` when
  `AUTH_MODE=dev` or `APP_ENV_KIND=live` ([ADR 0092](docs/adr/0092-no-wildcard-cors-with-dev-auth-or-in-live.md)).
  List the origins explicitly. The portal server still only warns on `*`.
- **Breaking (deployment):** `docker-compose.yml` and the release `docker-compose.yml` no longer
  default the database password to `tradocraft`. Set `POSTGRES_PASSWORD` (for example in `.env`);
  Compose refuses to start without it. An existing `pgdata` volume keeps the password it was created
  with.
- Docker base images are pinned to exact tags (`rust`, `debian`, `postgres`, `nginx`); the release
  workflow no longer pushes a `latest` tag.
- README status line rewritten.

### Security
- Portal uploads can no longer claim or probe existing file ids; the stored id is derived from company,
  contact, record and the client id.
- Identity provider fetches (JWKS and host lookups) have timeouts; a test locks in that a first
  sign-in never binds by an unverified e-mail.
- Tokens in the Flutter app moved to secure storage with a one-time migration; Android backup is off.
- Tenant isolation: a query-scan test checks every statement for `company_id`; four statements were fixed
  and the rest are allowlisted with a reason.

### Notes
- No Android release artifacts are published with this release: the release keystore and signing
  secrets are not provisioned yet. The Windows app, the Windows demo and the Docker images are published.

### Fixed
- Code-scanning alerts: workflow permissions and request-sized pre-allocation.
- Leptos pages no longer panic when left while a request is pending.

## [0.3.0] - 2026-11-25

### Added
- Portable Windows tutorial demo: a ZIP and a per-user setup EXE with bundled PostgreSQL and Typst,
  running offline on fictitious tutorial data (`windows-demo.yml`).
- Interactive tutorial database flow visualizer (`docs/tutorial-db-visualizer.html`).
- `.glb` 3D assembly models on products with a viewer of named nodes; fourteen models bundled with
  the tutorial products.
- Frontend UX phases 1 to 5: search clear button and responsive list header, active group label and
  top-bar search pill, five-item navigation bar with a More sheet, role-aware home overview,
  non-blocking tab editing in the product form.
- List group-by with group counts ([ADR 0089](docs/adr/0089-list-group-by.md)); the generic list and
  record form views now serve more entities (suppliers, products, orders); reusable one-to-many line
  editor; customer smart-button counts.
- Single-line quotation items, configurable autosave and environment ribbon updates; tutorial
  navigation shortcuts and Alt+Home.

### Changed
- Version references bumped to 0.3.0 across Cargo, OpenAPI, the Flutter app and the deploy files.

### Fixed
- Product form refresh after saving and closing a new-product tab; duplicate migration versions;
  model/gltf-binary allowed in `core.files`; stale tutorial product media queued for deletion.

## [0.2.0] - 2026-11-23

First tagged release. It packages the platform as it stood on that date; the modules below are
described in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and the roadmap status table.

### Added
- Rust API (Axum, SQLx, PostgreSQL), background worker and customer-facing portal server, with an
  OpenAPI document and a generated Dart client.
- Flutter app (Windows, Android, iOS, web) with the shared UI framework (theme tokens, dark mode,
  generic list, form and kanban views, chatter and activities; ADR 0077 to 0088).
- Sales: customers, contacts, opportunities, products with price zones, rebates, price lists, quotations
  with revisions, line remarks and options, order lifecycle, customer invoices, correction credits and
  annual rebates, negative unit prices, price flags and planned price corrections.
- Operations: stock ledger, purchasing with supplier invoices and three-way match, delivery,
  production orders, work centres, routings and operations, bills of materials with revisions, serial
  numbers and as-built genealogy.
- Service: helpdesk (SLA, teams, attachments, automation rules, reporting, several mailboxes including
  Microsoft 365, customer mail, reply templates, checklists, live updates, ticket bundles), knowledge
  base, field service with an offline technician queue, planning board for field jobs.
- Platform: customer portal, report builder, data import framework, audit log viewer, concurrent-edit
  protection, VAT number validation and lookup, accent-insensitive search, environment awareness,
  worker heartbeat, backup and restore runbook, document library and mail merge, product media.
- Tutorial environment with chapters 1 to 11, and recorded tutorial videos.
- Release workflow: backend and web Docker images on GHCR, Windows x64 zip, a packaged
  `docker-compose.yml` smoke-tested before publication.
- Safer defaults ([ADR 0070](docs/adr/0070-safer-defaults.md)): loopback-only CORS and dev
  authentication, non-root Docker user, `.env*` excluded from the Docker build context.

[Unreleased]: https://github.com/TradoCraft/TradoCraft/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/TradoCraft/TradoCraft/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/TradoCraft/TradoCraft/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/TradoCraft/TradoCraft/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/TradoCraft/TradoCraft/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/TradoCraft/TradoCraft/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/TradoCraft/TradoCraft/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/TradoCraft/TradoCraft/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/TradoCraft/TradoCraft/releases/tag/v0.2.0
