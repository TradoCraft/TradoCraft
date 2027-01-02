# Tutorial chapter dependencies

The chapter map currently unlocks in list order. The table records the dependencies
that matter when a chapter is offered outside that order. Chapter IDs are the existing
saved-progress keys.

| Chapter | Needs at entry | Produces or teaches |
| --- | --- | --- |
| 0 · `welcome` | A signed-in learner in a tutorial or test environment | Environment banner, tabs, and tutorial controls |
| 1 · `conveyors` | Standard demo setup and product editing access | `MOT-1P-037`, `MOT-3P-055`, `VFD-3P-055`, `CONV-BELT-1M`, interactive SVG assembly preview (with/without motor), and its active BOM |
| 2 · `plc` | Standard demo setup and product editing access | `PLC-BASE` (10 outputs), parallel output licenses (`PLC-LIC-30`, `PLC-LIC-50`, `PLC-LIC-100`), `PLC-EXP-RS485`, and `PLC-MASTER` |
| 3 · `displays` | Standard demo setup and product editing access | `DISP-RS485` (RS-485 bus) with I2C `MOD-I2C-SWIPE` (swipe card) and `SENS-I2C-TEMP` (temperature) |
| 4 · `sensors` | Standard demo setup and product editing access | `SENS-IR-24V` (digital input), `SENS-420MA` (4–20 mA), and PowerFET devices `SOL-PUSH` & `SOL-LABEL` |
| 5 · `suppliers` | The four core story products (`MOT-3P-055`, `VFD-3P-055`, `PLC-BASE`, `CONV-BELT-1M`), found by product code | Suppliers `TUT-SUP-A` and `TUT-SUP-B` with component prices |
| 6 · `buying` | Core story products and Supplier A with its component prices. The existing story carries `supplierAId` from `suppliers`. | An approved and sent PO, active MAIN warehouse/location if needed, two receipts, and component stock |
| 7 · `invoices` | Fully received tutorial PO and its `poId` | The match, approval, dispute, and payment workflow for supplier invoices |
| 8 · `manufacturing` | Core story products, an active conveyor BOM, and enough component stock for the build | A production division, a completed five-unit build, and output stock. It can create MAIN if needed. |
| 9 · `prices` | The four core story products under the current probe and a second demo price zone | `TUT-EXPORT` and `CONV-BELT-1M` priced in two zones |
| 10 · `customer` | The `TUT-EXPORT` price zone from `prices` | Maya's simulated enquiry, a threaded ticket and contact details, and the linked Brightwheel customer |
| 11 · `quotation` | Brightwheel, a priced `CONV-BELT-1M`, and the product ID used by the quantity check | An eight-unit quotation, production timing note, sent status, and PDF |
| 12 · `change` | The sent quotation and its ID, the customer, `CONV-BELT-1M`, ticket thread, and the stock and active BOM needed for order production | A revised quotation, a confirmed order, completed production for the order, and a separate stock build |
| 13 · `helpdesk` | Maya's tutorial ticket, which this chapter can find by sender and capture by ID | An internal note, tag, time entry, escalation, and a tour of prepared answers |
| 14 · `attributes` | `PLC-BASE` (Standard PLC), which this chapter can find by code or create via Assist | Seven company-specific `product`-scope attribute definitions (`relay_count`, `fet_count`, `digital_inputs`, `analog_4_20ma_inputs`, `rs485_ports`, `i2c_bus`, `licensed_outputs_tier`) and their typed values on `PLC-BASE` |
| 15 · `delivering` | The order of chapter 12, found by customer reference `TUT-PO-1` and fully produced | A stock reservation, a shipped delivery, the rebate turnover setting of `CONV-BELT-1M`, and a posted customer invoice |
| 16 · `books` | A posted customer invoice to Brightwheel | The generic chart of accounts, journals and account mappings, automatic posting, and entries for the earlier documents |
| 17 · `bank` | The Brightwheel invoice posted to the ledger (it has a payment state) | The company's bank account, a simulated CAMT.053 statement, and the invoice paid by its confirmed match |
| 18 · `paying` | `TUT-INV-001` approved and posted to the ledger, and the company's bank account to pay from | Voltaic's confirmed bank account, **One person may pay alone** switched on, and an approved payment run. It ends there: only a live environment makes the file for the bank (ADR 0135) |
| 19 · `figures` | A posted customer invoice in the ledger | Nothing: it reads profit and loss, the ledger behind an amount, the balance sheet, the cash flow and the aged balances |
| 20 · `scanning` | `CONV-BELT-1M` with stock in `MAIN` | Barcode `2000000000015` on `CONV-BELT-1M` and a posted stock count |
| 21 · `picking` | The demo customers `C0001` and `C0002`. Its first button makes the rest through the API: products `TUT-ROLLER`, `TUT-BEARING` and `TUT-BELT` in warehouse `TUT`, and the confirmed orders `TUT-PICK-1` and `TUT-PICK-2`, each with a planned delivery | One pick list over both deliveries, a short pick, packages, two shipped deliveries, and an order with one belt still to deliver |
| 22 · `calendar` | Maya's ticket (chapter 10) | A bookable room, and a meeting about the ticket with that room and a second person |
| 23 · `offers` | Supplier `TUT-SUP-B` (chapter 5) and `VFD-3P-055` | `VFD-3P-055` on the price list of `TUT-SUP-B`, with prices from today and planned ones, each with a break at 25 pieces, and a draft purchase order for 25 |
| 24 · `assets` | Supplier `TUT-SUP-B` (chapter 5) and the books with automatic posting (chapter 16) | Asset category `Machines`, the approved supplier invoice `TUT-INV-003` without an order, and an active fixed asset of 12,000 with one month of depreciation posted |
| 25 · `budgets` | Supplier `TUT-SUP-B` with the drive (chapter 23) and the books with automatic posting (chapter 16); chapter 24 gives the 200 to compare with | Cost centre `WORK`, two approved budgets of this year, and an approved purchase order for the workshop |
| 26 · `planning` | `TUT-CUST` with a price for `CONV-BELT-1M` (chapters 9 and 10), its active bill of materials (chapter 1) and supplier `TUT-SUP-A` (chapter 5); the approved order of chapter 25 is the one to move. Its first button makes the confirmed order `TUT-PLAN` for 32 conveyors through the API | A planning run without open proposals, a released production order for 24 conveyors and an approved purchase order for 13 motors |
| 27 · `repairs` | `TUT-CUST` (chapter 10), `CONV-BELT-1M` (chapter 1) and the workshop departments of the demo data. Its first button announces the repair `TUT-REPAIR` through the API | A parcel matched with the repair, and a repair with findings that was sent back |
| 28 · `service` | `TUT-CUST` (chapter 10) and the technician Tom of the demo data | A completed job with its time, parts and signature |
| 29 · `credit` | The posted and paid invoice of Brightwheel (chapters 15 and 17) and automatic posting (chapter 16) | A posted credit note of 200 euros that Brightwheel still has to get |
| 30 · `vat` | A company in Belgium, and the posted invoices of chapters 7, 15, 24 and 29 with automatic posting (chapter 16) | Nothing: it only reads the VAT return and the client listing |
| 31 · `yearEnd` | The books of chapter 16 with the sale to Brightwheel in an open fiscal year | The next fiscal year, and TradoCraft as the official ledger. The year itself is not closed |
| 32 · `landed` | The received goods of chapter 6 and `TUT-SUP-A` (chapter 5) | An approved transport invoice of 180 euros, spread over the two deliveries; a motor (`MOT-3P-055`) has an average cost of 122 euros |
| 33 · `putAway` | The approved purchase order for 13 motors of chapter 26, and warehouse `MAIN` | The receiving location `IN` and the rack `M-01` in `MAIN`, a put-away rule for `MOT-3P-055`, and 13 motors in `M-01`. From here on received goods go to `IN` by default |
| 34 · `replenish` | Free motors (`MOT-3P-055`) in a storage location of `MAIN` (chapter 33) | The picking location `P-01` with a minimum of 4 and a maximum of 10 motors, filled with 10 from `M-01`. From here on orders reserve motors from `P-01` first |
| 35 · `transfer` | Six free motors (`MOT-3P-055`) in one location of `MAIN` (chapter 33), and the warehouse `TUT` (chapter 21) | A finished transfer from `MAIN` to `TUT`, received in two parts: six motors in `TUT/MAIN` |
| 36 · `cycle` | Motors (`MOT-3P-055`) in `MAIN` (chapter 33). The figures in the texts come from the whole story: use since chapter 5, and the count of chapter 20 | A count plan for `MAIN` with classes A, B and C, and a posted planned count in which the motors were counted twice |
| 37 · `recall` | Brightwheel (`TUT-CUST`, chapter 10) with an e-mail address, and the demo customer `C0001`. Its first button makes the rest through the API: the product `TUT-SENSOR`, 20 of its lot `LS-2024-07` in warehouse `TUT`, and the shipped orders `TUT-RECALL-1` and `TUT-RECALL-2` | The blocked lot `LS-2024-07`, and a closed recall with two customers, one of whom got a mail |
| 38 · `ahead` | The conveyor `CONV-BELT-1M` with its bill of materials (chapter 1), the price of the motor at Voltaic (`TUT-SUP-A`, chapter 5) and Brightwheel (`TUT-CUST`, chapter 10). The figures in the texts come from the whole story: no free conveyors, and two free drives | A forecast of 20 conveyors for the month after next, Voltaic as the preferred supplier of the motor and closed for a week, the confirmed order `TUT-AHEAD-` with the month of the forecast for 5 conveyors, and automatic planning switched on |
| 39 · `benches` | The conveyor `CONV-BELT-1M` with its bill of materials (chapter 1), and one free motor and one free drive. The amounts in the texts come from its own steps and from € 45 an hour | The work centres `BENCH-1` and `BENCH-2`, a new active revision of the conveyor with the steps Assemble and Test run, and an order for one conveyor in progress, with its first step finished in 150 minutes. From here on, new orders for the conveyor have work steps, so the planning starts them earlier |
| 40 · `fullBench` | The active work centres `BENCH-1` and `BENCH-2` in the same division, and the steps of chapter 39 in the active revision of `CONV-BELT-1M`. Its button releases two orders through the API (notes `TUT-BENCH`), for 5 and 2 conveyors, on the first Monday on which both benches are free for 480 minutes | The two open orders, with the assembly of the small one on `BENCH-2` and the test runs on `BENCH-1` in another order. They reserve the free motors and drives |
| 41 · `chances` | A customer whose name contains Brightwheel (chapter 10) and the conveyor `CONV-BELT-1M` (chapter 1). The step about losing a sale needs another open opportunity; the demo data has three | A won opportunity of € 29,000 with a finished call and an accepted quotation for 20 conveyors, and one lost opportunity. No order: nothing is reserved or planned |
| 42 · `report` | Orders of at least two customers (chapters 12 and 21). A report on orders by customer with the pie chart that the learner shared before counts as done | A shared report of the learner, and a weekly mail of it as PDF. Nothing in the business data changes |
| 43 · `urgent` | The ticket of chapter 10, to try the rule on. A rule like the one of the story that the learner made before counts as done, and so does an open urgent ticket about the stopped conveyor | An automation rule that stays switched on, three tickets, and a mail to Maya that waits in the outbox |
| 44 · `once` | Maya's open urgent ticket about the stopped conveyor (chapter 43). The company uses the two languages of the article; otherwise a step asks to add the missing one. An article about a conveyor in two languages that the learner made before counts as done, and so does an open ticket of Robin Claes | A published article in the customer portal, an answer to Maya that waits in the outbox, and a ticket of a new customer |
| 45 · `late` | An active bank account in euros (chapter 17), an opening journal and the accounts for receivables and opening balances (chapter 16), and the demo customers `C0001` and `C0002`. Old invoices F-0118 and F-0131 that are in the books already, and the statement with the payment, are not made again | Two open invoices as opening balances dated today, a statement to Bêta that waits in the outbox, and a bank statement of € 500 that leaves € 740 open |

The production chapters also depend on the relevant production setup and permissions.
The existing full story uses the development admin as the learner. Selecting a path
should leave the signed-in identity and permissions in place.

## Entry points for the first two paths

- **Sales & CRM:** An opportunity exercise can start with a demo customer. To reuse the
  quotation chapter directly, prepare the tutorial customer and a usable cart price,
  then capture both IDs. The full story can still teach how those records were created.
  Order conversion and order production are later chapters with their own requirements.
- **Helpdesk:** A tutorial ticket with a stable identifier is enough to start
  `helpdesk`. A practice-data entry point can supply it independently of Sales.
  The full story should still resolve the ticket created by its simulated enquiry.
- **Progress:** Chapter completion and record readiness need separate checks. Skipping
  a chapter currently unlocks the next one. A skipped chapter cannot supply an ID or
  verify that the underlying record is ready.

## Browser regression coverage

Keep the full-story Playwright walkthrough to exercise module handoffs. Give the new
Sales and Helpdesk paths separate fresh-start tests. Fixture setup can create starting
records. The learner's actions should go through the UI, with outcomes checked from
the saved record or API.

The walkthrough is three tests, because one test has a 20-minute limit. The first plays
chapters 0–14 and saves the state of the browser. The second goes on from there, on the
same database, with chapters 15–29, and the third with chapters 30 and later. A test is
skipped when the one before it did not finish.

On the baseline at `2a3deb9`, all 97 focused Flutter tutorial tests passed, including
the required localization keys in all five languages. The full Playwright walkthrough
completed chapters 0–10 against a fresh PostgreSQL database. Both the full walkthrough
and a focused chapter 10 run verified the saved internal note, tag, 15-minute entry and
escalation separately from the completion card.

The baseline browser run exposed a gap in chapter 7. The second simulated email changed the
ticket version and the open ticket tried to save the customer link using the older version.
The chapter advanced even though the API rejected the update with `409 record_changed`.
The open ticket now refreshes after the simulated reply. The link step checks the saved
customer ID before advancing and recognizes a link that was already saved when resuming.
A focused browser run verified the reply in the open ticket and read the saved customer
link back from the API before proceeding to chapter 8.
