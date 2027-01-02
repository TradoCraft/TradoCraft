# Importing data

**Purpose.** Load the company's existing data (customers, products, prices, stock, open orders, open tickets) into TradoCraft, and run the cutover safely. The columns of each entity are in [[Import-Entity-Reference]].

## How the importer behaves

These rules are the same for every entity ([ADR 0029](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0029-csv-export-import.md), [ADR 0067](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0067-data-import-framework.md), [ADR 0100](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0100-import-translations-zone-prices-price-list-items.md), [ADR 0102](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0102-import-row-filters-and-duplicate-keys.md), [ADR 0103](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0103-import-external-references.md)).

- **All or nothing.** Every row is checked first and all problems are collected. If there is one error, nothing is written. Otherwise everything is written in one transaction.
- **Upsert by key.** A row whose key exists updates that record; a new key creates one. A key twice in a file is an error (unless you choose the first or last row, see below). Ids of existing records never change.
- **Nothing is deleted.** A record that is not in the file stays as it is. A translation or price list item that is missing from the file is not removed.
- **Only the columns in the file are touched.** For an existing record a column that is absent from the file keeps its value. A blank cell keeps the value of required or defaulted fields and clears optional ones; a new record gets the default. Text fields that must have a value cannot be emptied through a file.
- **Unchanged rows are neither written nor audited.** A re-import reports them as `unchanged`. Every created or updated record gets one audit event that names the import job.
- **Dry run.** A dry run does everything except write, and returns the same report.
- **Per-row error report.** Each problem has the row, the column and a message. The header is at its own row; in a spreadsheet the row is the sheet row. A run stops listing at 1,000 problems and says that there are more.

## Prerequisites

- The importing user has the permission `imports.admin` (the `admin` role has it) **and** the write permission of the entity:

  | Entity (key) | Write permission |
  |---|---|
  | `customers` | `customers.write` |
  | `products` | `products.write` |
  | `zone_prices` | `prices.write` |
  | `price_list_items` | `price_lists.write` |
  | `contacts` | `contacts.write` |
  | `suppliers`, `supplier_products`, `supplier_prices` | `purchasing.write` |
  | `stock_opening_balances`, `lot_opening_balances`, `serial_opening_balances` | `inventory.admin` (and `inventory.cost` for the column `unit_cost`) |
  | `exchange_rates` | `inventory.admin` and `inventory.cost` |
  | `open_sales_orders` | `orders.write` |
  | `open_quotations` | `quotations.write` |
  | `open_helpdesk_tickets` | `helpdesk.write` |
  | `budget_lines` | `accounting.write` |

  See [[Users-Roles-and-Modules]].
- The worker runs. Large files are imported by the worker as background jobs ([[Troubleshooting]]).
- The things the files refer to exist: the company, price zones, product families and packaging categories, price lists, warehouses and locations. Set them up first ([[Company-Settings]], [[Prices-and-Price-Lists]], [[Attributes-and-Products]], [[Warehouses-and-Numbering]]).
- A backup of the live database before you start ([[Backup-and-Restore]]).

## Formats and limits

The format is recognised from the file's bytes, not from its name.

| Format | Notes |
|---|---|
| CSV | UTF-8 (a byte order mark is accepted). The delimiter `;` or `,` is detected from the header line. Decimals accept `,` or `.` as decimal mark; a value with both (`1.234,5`) is rejected. Booleans accept `true/false/1/0/yes/no/y/n`. |
| XLSX, ODS | The first sheet is used unless you choose another. The header is the first row that is not empty. Values are read as stored, not as displayed. A percent cell showing `21%` holds 0.21 and imports as 0.21: enter 21 as an ordinary number. Formulas contribute their cached result; macros and external links are never evaluated. Date cells are read as dates. |
| `.xls`, `.xlsb`, other archives | Refused. Save as XLSX, ODS or CSV. |
| Parquet | Not supported yet (deferred). |

Header names are trimmed and not case-sensitive; columns can be in any order. An unknown or duplicate column is a header error, unless you map it away (below).

| | One request (runs at once) | Background job (worker) |
|---|---|---|
| File size | 5 MiB | 50 MiB |
| Data rows | 20,000 | 200,000 |
| Cells per row | 400 | 400 |
| Cells in the sheet | 2,000,000 | 5,000,000 |

A file within the "one request" limits is imported while you wait. A larger file, up to the background job limits, is queued and the worker runs it. A dry run of a large file is a job as well; applying it is a second job on the same stored file, which checks the file again. Progress shows the phases reading, validating and writing. A file beyond the job limits must be split; every file is atomic on its own, the set of files is not.

An uploaded file is kept for 7 days and then removed by the worker (unless a queued or running job still needs it), so backups grow by at most one week of uploads.

## The import wizard

In the app: Administration, tab **Import**. The screen is in the web UI and in the Flutter app.

1. Choose the file and upload it. The screen shows the format, the sheets, the header and the first 20 rows.
2. Choose the entity and, for a spreadsheet, the sheet.
3. Map the file's columns to the entity's fields (see *Help with columns* below). Unmapped file columns are ignored. Two file columns on one field, one file column on two fields, an unknown field or a missing key column are errors. A field can also get a **fixed value** that fills it in every row (read like a text cell, so `2027-01-01` is a date). Without a mapping the header must name the columns exactly as in [[Import-Entity-Reference]].
4. Optional: **Skip rows** by condition on a file column (`is`, `is not`, `empty`, `not empty`); a row is skipped when any condition holds. Skipped rows are not checked and cause no errors. The counts show how many were skipped, so check that a condition did not catch more than you meant.
5. Optional: **Duplicate keys**: report as error (default), use the first row, or use the last row. This is about repeated keys in the file only.
6. Optional, entities with external references (customers, products, contacts, suppliers): map `external_id` and `external_source` together to keep the old system's id on the record, and choose to match rows on the external id instead of the key. The record then keeps its own key; renaming through an import is not supported. Do not use `external_id` when the old system has no stable ids. For contacts the e-mail column may then be left out: a person without an e-mail address is identified by the external id alone (a row with neither is an error), see [[Import-Entity-Reference]].
7. Optional, zone prices only: skip rows whose product does not exist instead of reporting an error.
8. Run a **dry run** and read the report: counts of created, updated and unchanged records, skipped rows and errors. Download the error report (CSV with the columns `row`, `column`, `message`). Fix the file and run the dry run again. Changing skip rows or duplicate rules asks for a new check before Apply.
9. **Apply.**
10. Save the mapping under a name if you will import similar files again. Mappings are saved per company and entity; the screen proposes the saved mapping whose file columns all occur in the header.

Use an export as a header template. `GET /imports/entities/{key}/export?format=csv|xlsx|ods` needs `imports.admin` and the entity's read permission.

**Contact exports include everyone, even people without an e-mail address.** The export omits external references. A blank e-mail prevents the whole file from importing by e-mail. Exclude these rows or restore each contact’s existing `external_source` and `external_id` and match by external ID. A new reference can create a duplicate. See [Contacts](Import-Entity-Reference.md#contacts).

### Help with columns

Files from another system rarely name their columns like ours. The column step helps in three ways, in the web UI and in the app:

- **Languages anywhere in a header.** The header is split into parts on everything that is not a letter or a digit. A part that is an ISO 639-1 code together with a part equal to the field (`name`, `description`) names that language's field: `ITEM_NAME_EN_OLD` and `item_name_en__x` offer `name_en`. A header that only ends in a language (`title_fr`) offers that language's member of every per-language field, as before. Each per-language field also offers its member for every content language of the company, so a column whose language is written another way (a country code, for example) can still be mapped to `name_es`; a saved mapping keeps it. A member found this way is paired on its own only when the header names one language and no other column is paired with, or names, the same member; a header that names two languages names both members, so neither is paired for another column either.
- **Suggested fields.** A field whose name occurs as consecutive parts of the header (`ITEM_PRODUCT_TYPE_OLD` contains `product_type`) is listed first in that column's field list, marked *Suggested*, the longest match first. Suggestions are never chosen for you: a header that contains `external_id` is not necessarily the record's id. A header that names a field exactly is still paired by itself.
- **New additional fields from unpaired columns.** With `custom_fields.admin`, for an entity with custom fields, a column left on Ignore offers **New additional field…**. The dialog proposes a key from the header (lowercase, other characters as `_`, `f_` in front when it does not start with a letter, `_2`, `_3`, ... when the key is taken), a readable label in your language and a kind read from the column's values: all yes/no-like (`true/false/yes/no/1/0`) gives yes/no; all `YYYY-MM-DD` dates gives date; all numbers gives number; all dates of one common pattern (`DD/MM/YYYY`, ...) gives date and sets that date format on the column; at most 20 distinct values that repeat, none of several lines, gives a choice with those options; anything else is text. Everything can be changed before **Create**. The field is created at once, joins the field list without losing your edits, and the column is paired with `cf_<key>`; the dialog cannot be closed while the field is being created. If the key turns out to be taken by an active field of the same kind (an earlier attempt whose answer was lost), that field is chosen for the column and the message says so. **New additional fields for unpaired columns…** lists every column on Ignore with a checkbox; the checked ones are created one after another and each row says whether it was created and chosen for its column, or why not. Save the mapping afterwards as usual.

- **Missing price zones.** With `zone_prices`, the app names the zones of the file that do not exist yet and offers **Create price zones…** (permission `prices.write`).
- **Price lists from the file (web interface only).** When a `zone_prices` file has a column named `pricebook_name`, the column step shows **Price lists from this file**: each name with its zones. **Review missing price zones** creates the zones that are missing. **Review creation**, then **Create price lists**, creates the lists (permission `price_lists.write`). Give `valid_from` a fixed value first: it becomes the start date of the lists. The products on the lists are added separately. The section stays away when the column for the zone has a conversion, or when the company already has price lists that were not made this way.

### Getting past a refused value

A check writes nothing while any row has a problem. Under a problem that concerns one cell of your file you can add a rule instead of editing the file:

- **Leave this row out** adds a condition under **Skip rows**: every row where that column has that value is left out. For a value that only one row has, such as a wrong VAT number, that is just this row.
- **Import without this value** adds a change to the column that reads the value as an empty cell. The rest of the row is imported. On a record that exists already, an empty cell clears an optional field; a required or defaulted field keeps its value. It is not offered for key or required fields, or for a column that reads dates or looks up records.

Run the check again after adding rules. Remove a condition under **Skip rows**, or a change under the column's value changes. "Save mapping" keeps the rules. A condition holds the value of your file, so a saved mapping leaves the same value out of later files too.

## Cutover procedure

1. Rehearse in a test environment cloned from live, with the same files ([[Environments-and-Testing]]). Measure how long it takes and fix the files until the dry run has no errors.
2. Agree a freeze: from the moment you extract the data from the old system, nobody changes it, or you plan a second, smaller import of the changes.
3. Take a backup of live ([[Backup-and-Restore]]).
4. Import in this order, because later files refer to earlier ones. Each step is a dry run, a read of the report, then Apply:

   | Step | Entity | Needs |
   |---|---|---|
   | 1 | `customers` | price zones, VAT regimes |
   | 2 | `products` | product families, packaging categories |
   | 3 | `zone_prices` | products, price zones |
   | 4 | `price_list_items` | price lists, products |
   | 5 | `contacts` | customers |
   | 6 | `suppliers`, then `supplier_products`, then `supplier_prices` | products |
   | 7 | `stock_opening_balances`, then `lot_opening_balances`, then `serial_opening_balances` | products with the matching tracking, warehouses and locations |
   | 8 | `open_quotations` and `open_sales_orders` | customers (quotations need commercial terms for the company), products |
   | 9 | `open_helpdesk_tickets` | customers |

   Two entities stand apart. Import `exchange_rates` before you book receipts at a cost in another currency. Import `budget_lines` when the accounts, the fiscal year and a draft budget exist ([[Budgets]]).

   A supplier's catalogue with technical data is loaded from the one file with three saved mappings: `products` (new products, the supplier's code as `external_id`, and each specification column mapped to an `attr_<key>` field), then `supplier_products`, then `supplier_prices`. See [[Import-Entity-Reference]].

5. Spot-check in the app: counts, a few customers, products with prices, stock per location, an open order and a ticket.
6. Keep the files and reports with the project notes.

## Custom fields (`cf_<key>` columns)

Columns that only your company has (a service region, a maximum weight) are not columns of the standard entities. An administrator defines them first as **custom fields** for customers, contacts, suppliers or products (`custom_fields.admin`, the Additional fields section of the administration, see [[Custom-Fields]], or `POST /custom-field-definitions`; [ADR 0118](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0118-integrator-defined-custom-fields.md)). Each has a key (`service_region`), a kind (text, number, yes/no, date or choice) and a label per language. After that:

- In the import wizard each active field is offered in the field list, after the standard fields, as its label and `cf_<key>`; a file column with that name is paired by itself. In a file, or as a field in a mapping, the column is `cf_<key>`, for example `cf_service_region`. `GET /imports/entities` shows `custom_fields` (the name of the record kind) for the entities that have them; the other entities refuse `cf_` columns.
- A `cf_` column whose key is not defined, or has been retired, is refused before any row is read, and the message names the column.
- Cells follow the kind: numbers accept `,` or `.`, yes/no accepts `true/false/1/0/yes/no/y/n`, dates are `YYYY-MM-DD`, a choice must equal one of its option values. A bad cell is an error of its row and column, and nothing is written.
- An empty cell clears the stored value; a column that is not in the file leaves the values alone.
- A row whose standard columns are unchanged but whose custom values differ counts as `updated`; a row where nothing differs is `unchanged`. A check (dry run) gives the same counts and writes nothing.
- An export has one `cf_<key>` column for each active custom field of the company, after the standard columns.

## Changing values while importing (transforms)

A file from another system rarely uses our codes. A mapped file column can change its cells before the entity reads them, so the file does not have to be edited first. Each pair of a mapping takes at most one of the three below (not a fixed value). Saved mappings keep them. Upgrade older editors before changing mappings, since they may omit transforms. Workers must support transforms before you queue these jobs. Packs with transforms require format version 2. Transformed cells have a combined 128 MiB limit. See [ADR 0119](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0119-import-value-transforms-and-lookups.md).

- **Translate**: a list of `from` to `to`. A cell is compared trimmed and without regard to case. An empty `from` gives empty cells a default. Without a default, blank cells remain blank and normal field validation applies. For a nonblank value missing from the list, choose to keep it, clear it, or report an error naming the column and the value. Example: the column `Terms` holds `NET30` and `NET60`; map it to `payment_terms_days` with `NET30` to `30`, `NET60` to `60`, empty to `14`, and "report an error" for anything else.
- **Date format**: tell how the column writes dates, with `YYYY`, `YY`, `MM`, `M`, `DD`, `D` and separators, for example `DD/MM/YYYY` or `D-M-YYYY`. Add `[time]` at the end if the cells also carry a time of day (`DD/MM/YYYY[time]`); the time is dropped. Two-digit years 00 to 69 mean 2000 to 2069, 70 to 99 mean 1970 to 1999. A date that does not exist (31/02) or does not match is an error of that row. Spreadsheet dates pass through unchanged, including the time in date-time cells.
- **Lookup**: the cell holds the other system's id of another record, for example the customer id in a contacts file. Choose the entity (customers, products, contacts, suppliers) and the source label you gave when you imported those records with `external_id`. The cell becomes that record's key, so a contacts file maps to `customer_code` without knowing our codes. An unknown ID causes a row error. An empty cell stays empty. Looking up a contact returns the primary e-mail address. A contact without one cannot supply a value, even though its external ID can still identify it in a contact import. Import the referenced records first, with their external ids, and you need permission to read them.

**In the web wizard** (Administration, Import, step 3 "Columns"): every column that has a field has a button under its field that says what it does now: "As is", "Translate (4)", "Date DD/MM/YYYY" or "Look up Customers". It opens the dialog "Change values":

- **Translate values**: "Load values from file" lists the different values of that column (with how many rows have each) so you only fill in what each becomes; "Add a row" adds one by hand, and a row with an empty file value is the default for blank cells. Choose what happens to other values: keep, make empty, or report an error.
- **Read a date format**: pick `DD/MM/YYYY`, `DD-MM-YYYY`, `MM/DD/YYYY` and so on, or type your own, and tick "may include a time" if needed. The preview shows how a few values of the file come out, or "not recognised". For a field that takes a date the dialog starts on this choice.
- **Look up another record**: choose the kind of record and give the name of the other system (the label used for its ids). The names already in use for that kind of record are listed under the field with the number of external references for each, and offered while you type; when there is only one it is filled in, and another name can still be typed. When nothing of that kind was imported with an id of another system yet, the dialog says so: import those records first. Only records that keep other systems' ids are offered.

The changes belong to the file column: choosing another field for the column keeps them, and setting the column to Ignore removes them (the wizard says so). "Save mapping" stores them and "Use" or a matching saved mapping brings them back. Changing them makes an earlier check out of date, so check again before importing. Conditions under "Skip rows" see the original values of the file. Problems found in changed values name the column of your file.

**In the app** (Administration, Import, Columns): the same choices are under each mapped column as "Change values", with the current choice after it (for example "Change values: Translate (4)"). The dialog has the same three kinds. The date preview and the checks of a translation (no value twice, at most 500 values) run in the app before you save, and the server repeats them. A column that is set to Ignore loses its change; a saved mapping keeps it and brings it back when you take that mapping. The source of a lookup is suggested in the same way: the sources in use for the chosen entity are listed with their counts and offered while you type, a single one is filled in, and a line says so when there are none yet.

The order is fixed: skip-row conditions look at the raw file first, then translate or date format, then lookup, then the usual checks and the duplicate-key rule. A row refused by a transform is reported like any other row error, and then nothing is written.

## Import profiles: a migration set-up as a file

The saved mappings of a migration, with their changes to values, fixed values, skip-row conditions and rules, and the additional fields they use, can be taken out of one installation as a single file and put into another: from your test environment to the live one, or to the next company that comes from the same system. The file is an **import profile** ([ADR 0122](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0122-portable-import-profiles.md)). It holds set-up only: no ids, no company, no user, no rows and no file contents. Keep it with the project's files; TradoCraft ships none.

**Export** (Administration, Import, step "Columns", **Export profile…**, in the web wizard and in the app): tick the saved mappings to include, of any entity, give the profile a name and save the file `<name>.import-profile.json`. It holds those mappings and exactly the additional fields their columns name (`cf_<key>`, also when the field gets a fixed value). If a mapping names an additional field that no longer exists or is inactive, the export says so and still writes the file.

**Import** (same place, **Import profile…**): choose the file. Nothing is stored yet; you first read what importing it would do:

- **Additional fields.** A field the company does not have *will be created*. A field that exists is *kept as it is*, always: an import never changes a field you already have. The note says what differs from the profile. If your field is a choice that lacks options the profile has, you are told which, because rows with those values are refused until you add the options ([[Custom-Fields]]).
- **Saved mappings.** A new one *will be created*. One that exists and is the same needs nothing. One that exists and differs is yours to decide: keep the company's mapping (the default) or replace it with the profile's.
- **Problems** stop the import as a whole, and nothing is stored: a field that exists with another type; an inactive field that a mapping uses (activate it first); a mapping that does not fit this installation (an unknown field, a lookup into records that keep no external ids, an entity whose module is switched off). Each problem is listed with its field or mapping.

Then press **Import**. Importing the same profile again changes nothing. You need `imports.admin`, and `custom_fields.admin` when the profile creates a field (also for the check).

From a script:

```bash
# Export two saved mappings (ids from GET /api/v1/imports/mappings)
curl -sS --fail-with-body -X POST "$API/api/v1/imports/profiles/export" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" \
  --data '{"mapping_ids": ["<id>", "<id>"], "name": "Legacy migration"}' -o legacy.import-profile.json

# Check it on the other installation: nothing is stored
jq '{profile: ., dry_run: true}' legacy.import-profile.json | curl -sS -X POST "$API/api/v1/imports/profiles/import" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" --data @-

# Import it; "on_existing_mapping" is "replace", "skip" or "error" (the default)
jq '{profile: ., dry_run: false, on_existing_mapping: "replace"}' legacy.import-profile.json | curl -sS -X POST "$API/api/v1/imports/profiles/import" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" --data @-
```

The answer lists every field and mapping with its `action` (`would_create`, `would_replace`, `created`, `replaced`, `skipped`, `unchanged` or `conflict`), the `warnings`, the number of `conflicts` and whether the profile was `applied`. With one conflict nothing is applied. A profile written by a newer version of TradoCraft is refused with a message that says so.

A profile does **not** carry: the data itself; the records your mappings refer to (price zones, price lists, product families, VAT regimes, which you configure or load with a pack, see [[Integrator-Guide]]); the external ids already stored on records; or import scripts. It is not signed: import only files you made or trust.

## Re-running safely

- Customers, products, prices, contacts, suppliers and price list items: a corrected file can be imported again. Changed rows update, identical rows are `unchanged`.
- Zone prices: a price that is already in effect (`valid_from` today or earlier) is history and is not changed; add a new dated price instead. A planned price can be corrected.
- Opening balances: an identical re-import is unchanged. A different quantity for a posted balance is an error: correct it with a stock adjustment in the app. A serial already posted to another location needs a stock transfer.
- Open orders, quotations and tickets: each source number identifies one record. An identical retry is unchanged, even after the record was edited in the app. A changed or additional line for a number that was already imported is an error: correct it in Sales or Helpdesk. Always supply all lines of an order or quotation in the same file.
- An import run that fails with an error list wrote nothing, so fix and run again.

## Import scripts (optional)

For data that needs cleaning before it fits a file, an operator can install scripts that turn the customer's own exports into import files ([docs/import-scripts.md](https://github.com/TradoCraft/TradoCraft/blob/main/docs/import-scripts.md)). A script produces a preview and files; you review and download them and then use the normal import above, under its normal permissions.

1. Build the script and install the executable outside the repository, for example `dart compile exe path/to/script.dart -o /opt/tradocraft/scripts/normalize-catalog`.
2. Set `TRADOCRAFT_SCRIPT_DIR` (for the API process) to a directory that only deployment operators can write, and add one JSON manifest per script:

   ```json
   {
     "id": "normalize-catalog",
     "label": "Normalize catalog",
     "executable": "/opt/tradocraft/scripts/normalize-catalog",
     "inputs": [
       {"key": "catalog", "label": "Catalog CSV", "kind": "file"},
       {"key": "effective", "label": "Effective date", "kind": "date"}
     ],
     "outputs": ["catalog.csv", "issues.txt"]
   }
   ```

3. The executable gets one argument per input in manifest order (a file is a relative path to a CSV copy; a date is ISO), then an output directory name. It writes the declared UTF-8 files there and exits with 0 (ready), 2 (preview with review issues) or any other code (failure).
4. Open the Import screen, choose the script, give the inputs and read the output.

The runner clears the child environment, allows 20 seconds per run and 8 MiB of input and of output, and runs two previews at a time per API process. Scripts run with the API process's operating system identity: install only trusted executables. A Dart editor for drafts is under Administration, Scripts, in the web interface only (permission `users.admin`).

## Common problems

| Symptom | Cause and fix |
|---|---|
| 403 or no Import tab | The user lacks `imports.admin` or the entity's write permission. |
| Header error naming a column | An unknown or duplicate column, or a missing key column. Map the column or rename it. |
| `N values but the header has M columns` | A row is wider or narrower than the header. |
| `unknown price zone ...`, `unknown product ...`, `Use an active customer code.` | The referenced record does not exist yet, is inactive, or the code differs. Import in the order above. |
| `... already imported with different values. Correct it in Sales.` (or Helpdesk) | A source number was imported before with other values. Correct in the app, or use a new source number. |
| A job stays `queued` | The worker is not running. Start it; jobs are picked up in order. |
| A job fails with "interrupted, check the data and run it again" | The API stopped while a small import ran; nothing is applied unattended. Check the data and run it again. |
| A job fails with "the import stopped three times without finishing" | The worker died three times on it. Check the worker log and the file size. |
| Percentages come out 100 times too small | A spreadsheet percent cell was read as stored (0.21). Enter 21 as a plain number. |

Related: [[Import-Entity-Reference]], [[Integrator-Guide]], [[Troubleshooting]].
