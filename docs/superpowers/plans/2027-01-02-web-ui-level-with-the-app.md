# Web UI level with the app: roadmap

**Goal:** everything an office user can do in the Flutter app can also be done in the Leptos web UI
(`crates/web-ui`), in the same languages and with the same safeguards.

Follows [Leptos module parity](2026-11-28-leptos-module-parity.md), which brought the modules to the web.
Measured on 2027-01-02, on `main` at `a4345e76`.

## 1. Where we stand

| | App | Web UI |
|---|---|---|
| Accounting | complete | **nothing** |
| Pages of the other modules | all | all, except the stock value |
| Interface texts | 6,063 entries, in five languages | about 420 entries can be translated; most text is fixed English |
| Tutorial | 44 chapters | 12 chapters |
| Lists | saved favourites, grouping, CSV/Excel/ODS export | search and filters, on some lists more |

How this was measured: the API calls each client makes were compared by path, and the English labels of the app were
searched for in the web UI. Both only point to places to look. A label can be worded differently in the web UI,
and a call can be made without every field. **So each part starts with a field-by-field comparison of its screens.**

## 2. Gaps found

**Whole areas**
- Accounting: about 100 operations of the API, 10,700 lines in the app.
- Finance: payment runs, supplier bank accounts, sending over Peppol and its settings, landed costs, supplier credit
  notes, an asset from an invoice line.
- Inventory: stock value with its file, the cost price of a product, reservations on the stock page of a product.
- Planning (MRP): the automatic planning schedule.

**Inside modules** (no API call found in the web UI)
- Helpdesk: teams, ticket to lead or order, remove a tag, link or time entry, repairs of a ticket, question from production.
- Purchasing: the budget check on an order, the budget report, the price of a supplier for a quantity.
- Contacts: open and edit an existing contact.
- To-do: change the order, mail reminders.
- Quotations: earlier remarks of a product. Portal: suggested articles while typing a question.
- Configurator: delete a saved configuration.
- Account: personal preferences (autosave, shortcuts).

**Shared by all screens**
- Favourites of a list, and export as Excel or ODS.
- The history of a record, and its numbers in other systems.
- A warning when a colleague changes the record you have open, and one before you leave unsaved work.
- Printing labels, and scanning with a camera. Signing on the screen: the web UI asks for an image file.

## 3. The road

One part is one pull request, unless the comparison shows that it must be split.

### Stage 1: foundations (3 parts)
First, because every later screen uses them; otherwise each would be changed twice.
- [x] **1.1 Languages.** A fixed way to put texts in the catalogue, translations for Dutch, French, German and Spanish delivered with
  the program, and a check that refuses new fixed text. The shell, the shared components and one module move over as the example. ADR.
- [ ] **1.2 Lists and records.** Favourites, grouping, export (CSV, Excel, ODS), record history, numbers in other systems.
- [ ] **1.3 Safe editing and a parity check.** Warnings for a changed record and for unsaved work. A script in CI lists the API calls
  that the app makes and the web UI does not; the list may only get shorter.

### Stage 2: accounting (6 parts)
- [ ] **2.1 The books.** Accounts, journals, entries (make, post, reverse), the ledger of an account, analytic accounts.
- [ ] **2.2 Setup and automatic posting.** Setup, account and VAT mappings, posting of older documents, export to the accountant.
- [ ] **2.3 Who owes what.** Open items, payments, matching, aged balances, customer statements.
- [ ] **2.4 Bank.** Bank accounts, statement files, matching lines, matching rules.
- [ ] **2.5 Reports and VAT.** Trial balance, balance sheet, profit and loss, VAT, the Belgian return and listings with their Intervat files.
- [ ] **2.6 Assets, budgets and year-end.** Assets and depreciation, budgets, revaluation, periods, closing a year.

### Stage 3: finance and stock value (3 parts)
- [ ] **3.1 Paying suppliers.** Supplier bank accounts, payment runs, the payment file.
- [ ] **3.2 Invoices.** Peppol connection, sending and its problems, supplier credit notes, landed costs, asset from a line.
- [ ] **3.3 Stock value and planning.** Stock value, cost price, reservations, automatic planning, budget check and report in purchasing.

### Stage 4: module by module (6 parts)
Each part: compare field by field, close the gaps, and move all its texts to the catalogue.
- [ ] **4.1 Helpdesk, contacts, knowledge base, to-do**
- [ ] **4.2 Products, price lists, configurator**
- [ ] **4.3 Customers, opportunities, quotations, orders**
- [ ] **4.4 Purchasing, inventory, delivery, shipping**
- [ ] **4.5 Production, planning, field service, repairs, packages**
- [ ] **4.6 Reports, calendar, administration, sign-in, preferences and shortcuts, customer portal**

### Stage 5: workshop, phone and tutorial (4 parts)
- [ ] **5.1 Scan and print.** Labels, camera where the browser allows it, scanner settings.
- [ ] **5.2 Phone and tablet.** Signature on the screen, photos from the camera, every screen usable at phone width.
- [ ] **5.3 Tutorial, first half.** The 32 chapters the web UI lacks, in all languages.
- [ ] **5.4 Tutorial, second half.**

That is 22 parts. The accountant can work in the web UI after stage 2, and finance as a whole after stage 3.

## 4. What stays in the app

- Work without a connection (field service) and the hardware scanner of Android handhelds.
- Switching between servers: in a browser each server has its own address.

These depend on the device. Offline work in the browser can be a later project of its own.

## 5. When a part is done

- No field, button, filter or message of the app's screens is missing without a reason in the pull request.
- The same permissions are shown and hidden; the web UI never offers what the server refuses.
- All texts are in the catalogue, in five languages.
- A browser test runs the main path and one refusal; unit tests cover the rules. All checks of CI pass.
- CHANGELOG, this plan and the wiki are updated.

**New features** built in the meantime get their web screen in the same or the next pull request. Otherwise the gap grows again.
