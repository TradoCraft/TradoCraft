# 0067 — Data import framework: one importer, CSV/XLSX/ODS readers, admin screen, background jobs

**Status:** Accepted (extends [ADR 0029](0029-csv-export-import.md))

**Context.** Customers and products import from CSV (ADR 0029). The entity code in
`crates/crm/src/csv.rs` and `crates/products/src/csv.rs` repeats the same skeleton (handler, plan,
lock, replan, write, audit), so every further entity would copy it again. Onboarding data arrives as
spreadsheets far more often than as CSV, with headers that do not match ours, and in files larger
than one request should carry. This is D10 of the roadmap. This record covers the shared importer,
the spreadsheet formats, the admin screen and background jobs. Parquet and further entities
(contacts, suppliers, stock opening balances, quotations, orders, tickets) follow in their own
changes on the interfaces defined here.

**Decision.**

*Everything ADR 0029 says about semantics stays*: upsert by code, only the columns present are
touched, every row validates first and all errors are collected, any error means nothing is
written, one transaction, one audit event per created or updated record, unchanged rows are neither
written nor audited, nothing is deleted, replanning on a concurrent unique-key conflict. The existing
endpoints, their permissions and their CSV behaviour do not change.

**1. One importer in `core`.** `crates/core/src/import/`:

| Part | Responsibility |
|---|---|
| cell model | `CellValue`: empty, text, number (exact decimal), boolean, date, date-time. The typed accessors (`text`, `trimmed`, `decimal`, `int`, `boolean`) of ADR 0029 read from it. |
| readers | bytes in, one table of typed cells out; format detection; limits |
| `Importable` | what an entity supplies: its columns, its key column, its lookups, how a row becomes a planned change, how equality with the stored record is decided, create and update |
| engine | everything shared: header binding, duplicate keys, `SELECT ... FOR UPDATE` of the named records, classification (create, update, unchanged), dry run, the write loop, audit, replanning, the report |
| writers | a table of typed cells out as CSV, XLSX or ODS |

`crm` and `products` keep only what is theirs (columns, defaults, lookups, row rules, writes) and each
exposes its entity publicly. A registry of the entities is assembled in the new crate
`tradocraft-imports`, which also holds the admin routes and the job runner; the API and the worker
both use it.

**2. Formats.** The format is detected from the bytes, never from the file name or content type: a
zip archive with an OpenDocument spreadsheet `mimetype` is ODS, one with `xl/workbook.xml` is XLSX
(macro-enabled `.xlsm` included), any other zip and the legacy binary formats (`.xls`, `.xlsb`) are
refused with one error, everything else is read as CSV.

*XLSX and ODS* are read with `calamine`:

* The first sheet is used unless `sheet=<name>` names another one; an unknown name is an error that
  lists the sheets. The header is the first row that is not empty; rows that are entirely empty are
  skipped. `row` in an error is the row number in the sheet.
* Values are taken as stored, not as displayed: a number is a number whatever its format, a date is a
  date, a boolean is a boolean. A formula contributes its cached result; a formula without one is an
  empty cell. A cell that holds a spreadsheet error (`#N/A`, `#REF!` ...) is a row error, and so is
  a time or duration cell (ODS `time-value`, XLSX durations): no field takes one.
* *Percent formats are read as stored.* A cell that shows `21%` holds 0.21 and imports as 0.21, not
  21. Formatting a percentage cell as a number does not change its stored value: the cell still
  holds 0.21 and shows 0.21. To import 21, enter the needed value as an ordinary number (21) in
  the column, or multiply the stored fractions by 100 before the import. The file does not say how a
  cell was formatted once it is read, and guessing from the format would make the same file import
  differently depending on how it was saved.
* Macros and external links are never evaluated; only cell values are read.
* Before anything is unpacked the archive directory is checked: the sum of the declared uncompressed
  sizes and the number of entries must stay within the limits below, otherwise the file is refused
  with one error (zip bombs). Row and cell limits are enforced while reading, and they count every
  row that is read: a row with a spreadsheet error cell counts like any other, and a file of exactly
  the row and column limits is read (since ADR 0100 raised the cells per row, a file also stays
  within the cells in the sheet).
* *XLSX* is read cell by cell, so a sparse sheet never allocates its bounding box. The cells of a
  row must come in column order; a file that does not is refused with one error naming the row.
  The file stores a repeated text once, so the text of the cells is counted per cell, against the
  declared unpacked size.
* *ODS* cannot be streamed: `calamine` expands the whole of `content.xml` into dense ranges when the
  workbook is opened, and repeated rows and columns make that possible from a few bytes. A scan of
  `content.xml` therefore runs first (`quick-xml`, no allocation per cell) and refuses a file whose
  sheets would expand beyond the limits. It counts what `calamine` stores: every cell that has a
  value, a formula, a value type or an error mark (not only the ones with a value type), counted
  from column A in every row, over all sheets together; the used rectangle (counted from the first
  used column); repeated rows as the rows they stand for; and the text of the cells, a repeated
  cell once per repetition, against the declared unpacked size. Tables inside tables and cells
  inside cells are refused.
* *Error lists are bounded.* A report lists at most 1 000 problems and ends with one more saying
  that others exist; reading and planning stop collecting there. The row count of a file counts a
  row once however many of its cells are errors.

*Typed cells and fields.* A text field accepts a number cell (a code or postal code typed as `1000`
is the text `1000`, without a trailing `.0`) and a date cell (ISO 8601). A number field accepts a
number cell, or a text cell under the CSV rules (`,` or `.` as decimal mark). A binary float is
converted through its shortest decimal representation, so `7.5` is exactly 7.5; the decimals rules
of the field then apply as for CSV. A boolean field accepts a boolean cell, the numbers 1 and 0, or
the CSV keywords. The whitespace rules of ADR 0029 apply to text cells of every format. The
apostrophe rule for formula characters is a CSV rule only: spreadsheet files store text as text.

*CSV* is unchanged.

**3. Export.** `GET /customers/export` and `GET /products/export` take `format=csv|xlsx|ods`
(default `csv`). The spreadsheet files have one sheet named after the entity, the header row, text
columns as text cells (a code `00123` keeps its zeros, a value that starts with `=` is text, not a
formula), decimals as number cells and booleans as boolean cells. XLSX is written with
`rust_xlsxwriter`; ODS by a small writer of our own on the `zip` crate (one sheet of typed cells does
not justify another dependency tree). An export in any of the three formats imports back as
everything `unchanged`.

**4. Limits.**

| | One request (entity endpoints, admin screen inline) | Background job |
|---|---|---|
| File size | 5 MiB | 50 MiB |
| Data rows | 20 000 | 200 000 |
| Cells per row | 400 (100 before ADR 0100) | 400 (100 before ADR 0100) |
| Cells in the sheet (data rows; the header is not counted) | 2 000 000 | 5 000 000 |
| Declared unpacked size of the archive | 64 MiB | 512 MiB |
| Archive entries | 1 000 | 1 000 |

**5. Admin screen** (Administration, tab *Import*). Upload a file, choose the entity and the sheet,
map the file's columns to the entity's fields, dry run, read the report, apply. All of it needs the
new permission `imports.admin` (always on, like `users.admin`; role `admin`) **and** the write
permission of the chosen entity (`customers.write`, `products.write`, ...). The menus on the customer
and product lists keep working with the entity permission alone and now take the three formats.

*Column mapping.* A mapping is a list of `file column → field`. File column names are compared
trimmed and case-insensitively. File columns that are not mapped are ignored; two file columns on
one field, one file column on two fields, an unknown field, or a missing key column are header
errors. Without a mapping the header
must name our columns exactly, as in ADR 0029. The screen proposes the saved mapping whose file
columns all occur in the header, else it pairs equal names. Mappings are saved per company and
entity under a name. (Later the screens also pair a column with the one per-language member its
header names by its parts, as `ITEM_NAME_EN_OLD` names `name_en`, when no other column takes it,
and list first, without pairing them, the fields whose name occurs in the header.)

*Tables* (migration `20270208000001_imports.sql`, schema `core`):

| Table | Holds |
|---|---|
| `core.import_files` | an uploaded file: company, file name, detected format, size, the bytes, uploader. Separate from `core.files` (other types, sizes and lifetime). Removed 7 days after upload by the worker. |
| `core.import_mappings` | company, entity, name (unique together), the column pairs, who saved it |
| `core.import_jobs` | one run: company, entity, file, sheet, the column pairs used, `dry_run`, status (`queued`, `running`, `done`, `failed`, `cancelled`), phase, total and processed rows, the counts, the errors (at most 10 000 are kept, with the full count), a failure message, requester, timestamps, attempts, heartbeat, the claim token and whether the run is inline (migration `20270208000002_import_job_claims.sql`) |

*Endpoints* under `/imports` (all `imports.admin`):

| Endpoint | Result |
|---|---|
| `GET /imports/entities` | the entities the caller may write, with their columns (name, type, required for a new record) |
| `POST /imports/files?filename=` | raw body; stores the file; returns its id, format and sheets |
| `GET /imports/files/{id}/preview?sheet=` | header columns, row count and the first 20 rows as text. The file is read within the job limits but only 20 rows are held; the others are counted |
| `GET /imports/mappings?entity=`, `PUT /imports/mappings`, `DELETE /imports/mappings/{id}` | saved mappings |
| `POST /imports/jobs` | `{ file_id, entity, sheet, columns, dry_run }`. Within the one-request limits the run happens in the request and the finished job is returned (`200`); beyond them the job is queued (`202`) |
| `GET /imports/jobs`, `GET /imports/jobs/{id}` | history and progress |
| `GET /imports/jobs/{id}/errors` | the error report as CSV (`row`, `column`, `message`) |
| `POST /imports/jobs/{id}/cancel` | cancels a job that is still queued |

A run with errors is a finished job (`done`) whose report has errors and zero counts; `failed` is
for a run that could not be carried out (unreadable file, lost permission, worker fault).

**6. Background jobs.** The worker claims the oldest queued job (`FOR UPDATE SKIP LOCKED`), marks it
running and runs the same engine. **All or nothing is kept**: the whole file is validated, then
written in one transaction. The price is that the row locks on the named records are held for the
whole run, which is why a job has a hard cap instead of chunked commits. Progress (phase
`reading`, `validating`, `writing`, and processed rows) and a heartbeat are written on a separate
connection, since the import transaction is not visible until it commits. The heartbeat starts
before the file is read: reading 50 MiB is long enough for a job to look dead.

*Claims.* Whoever sets a job to `running` (a worker's claim, an inline start) also sets a fresh
`claim_token`. Progress, heartbeat and outcome are written only while that token is on the row, and
the run checks it again before it writes the records and before it commits; requeueing clears it.
A run that went quiet, was reclaimed and wakes up later therefore cannot overwrite the run that took
its place, and writes nothing.

*Inline runs.* The admin screen's run within the one-request limits is a task of its own, so a
client that goes away (a closed tab, a proxy timeout) does not cancel it half way; it finishes and
stores its outcome. If the process dies in the middle, the job is `running` and inline with a stale
heartbeat: the worker **fails** it ("interrupted, check the data and run it again") rather than
queueing it, since nobody is waiting for the result and an import must not be applied unattended
minutes later. A dry run of a large file
is a job too; applying it is a second job on the same stored file, which validates again.

The job runs as its requester: the worker loads that user with the roles and modules of the job's
company at run time. If the user is gone or no longer holds `imports.admin` and the entity's write
permission, the job fails and nothing is written. A running job whose heartbeat is older than five
minutes (a worker that died; its transaction rolled back) is queued again, unless it is an inline
run (see above). The attempt is counted at
the claim; a stale job that has been claimed three times fails with "the import stopped three
times without finishing". A cancelled job is never claimed.

One worker step covers it, in this order: requeue or fail stale jobs, run queued jobs (at most ten
per pass, each in a task of its own so a panic ends only that run), remove old files. The step runs
in a loop of its own inside the worker process, with the same interval as the main loop and never
two passes at once, so a long import does not delay mail or SLA escalation; the worker heartbeat
(ADR 0052) stays with the main loop. Stopping the process cuts a running import off; the job is
queued again after five minutes.

A file older than 7 days is removed, except when a queued or running job still refers to it. A job
that waited a week for a worker keeps its file and runs; the file goes in a later pass. For a
removed file the job row stays with no file.

*Blocking work.* Parsing and writing spreadsheets is CPU work: the entity endpoints, the preview, the
upload check and the job's read all run it in `spawn_blocking`.

*Export errors.* A value a format cannot hold (a control character in ODS, a text longer than a
cell in XLSX) fails the export with the row, its first value and the column named.

**7. Audit.** `data.source` is `csv_import`, `xlsx_import` or `ods_import`. A run through the admin
screen or a job adds `data.import_job` with the job id.

**Alternatives.**

* *Convert every cell to text and reuse the CSV path.* Simple, but a number would be read through its
  display format and a date through the locale of the file: exactly the errors typed cells avoid.
* *Chunked commits for large files.* Shorter locks and no cap, but a failure half-way leaves a
  partial import, which ADR 0029 rules out.
* *Store uploads in `core.files`.* It is sized and typed for images and PDFs shown to users;
  import files are larger, short-lived and never served to anyone but their uploader.
* *A generic job queue.* Only imports need one today; the table is specific and can be generalised
  when a second kind of job appears.
* *The client keeps the file and sends it again for every step.* No server storage for small files,
  but a job needs the file on the server anyway, and two paths would have to be kept alike.

**Consequences.** Four new dependencies (`calamine`, `rust_xlsxwriter`, `zip` and `quick-xml`, the
last for the ODS scan; `calamine` brings it in anyway). A new entity is one
`Importable` implementation and a registry entry; it gets the formats, the admin screen and jobs for
free. A large import blocks edits to the records it names until it ends. Import files live in the
database for a week, so backups grow by at most the uploads of that week. A spreadsheet whose cells
are stored as text (numbers typed with a leading apostrophe) is read under the CSV rules, so such
files keep working. Parquet needs a reader that yields the same cells in row batches and nothing
else.


### Open sales orders at cutover

Choose **Open sales orders** in the import wizard. Supply one row per remaining order line:

```csv
source_order_number,line_number,customer_code,order_date,currency,customer_reference,vat_regime,product_code,quantity,unit_price,vat_rate
LEGACY-17,1,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-100,2,12.34,21
LEGACY-17,2,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-200,1,6.32,21
```

Include all lines of each order in one file and repeat its order details on every row.
`line_number` is a positive integer unique within the order. Use active customer and
product codes, the original order date and agreed net unit prices before VAT. Quantities are
the outstanding quantities in the product's current unit. `customer_reference` is optional,
and `vat_regime` defaults to `domestic`. Use a zero VAT rate for other supported regimes.

Each source order number identifies one import within a company. The importer assigns a
TradoCraft order number, creates confirmed revision 1, and snapshots the customer for
order documents and billing. The source order number is searchable in Sales. Identical
retries leave existing lines unchanged. Changed or additional lines for an already imported
order require a correction in Sales. The dry run and execution report count source lines.


### Open quotations at cutover

Choose **Open quotations** and supply one row per line:

```csv
source_quotation_number,line_number,customer_code,quote_date,valid_until,status,currency,vat_regime,notes,product_code,quantity,unit_price,vat_rate
LEGACY-Q17,1,C0001,2026-12-01,2027-01-15,sent,EUR,domestic,,UNIT-100,2,12.34,21
LEGACY-Q17,2,C0001,2026-12-01,2027-01-15,sent,EUR,domestic,,UNIT-200,1,6.32,21
```

Include all lines of each quote in one file and repeat its header values on each row.
Use positive line numbers, active customer and product codes, and the original net unit
price before VAT in the product's current unit. The customer needs commercial terms
for the importing company. Notes are optional. The VAT regime defaults to `domestic`,
and other supported regimes require a zero VAT rate.

The import assigns a TradoCraft number and stores revision 1. Use `draft` for an editable
offer, or `sent` for an offer already issued by the source system. The latter is eligible
for the normal acceptance and conversion workflow. Importing it sends no email and keeps
the original sent date unspecified (`sent_at` stays empty: the file has no send date, and
neither the import time nor the quote date is the date the offer was really issued). Reports
that filter or show the sent date therefore leave these quotations out; select them by status.
Editing a draft uses the normal quotation repricing rules.

Search Sales by the source quotation number to find the quotation and later revisions.
An identical retry leaves the quotation unchanged even after editing or conversion. The
import rejects changed or additional source lines for the same company and source number.
Exports contain the original imported values. Dry-run and import counts refer to source lines.


### Open Helpdesk tickets at cutover

Choose **Open Helpdesk tickets** and supply one row per case:

```csv
source_ticket_number,subject,status,priority,customer_code,category,contact_name,contact_email,language,body
LEGACY-T17,Pump stops after startup,pending_customer,high,C0001,service,Ada,ada@example.com,en,Awaiting diagnostic readings.
```

The source ticket number, subject, status and priority are required. Open statuses are
`new`, `open`, `pending_customer` and `pending_internal`. For new rows, a supplied
customer code must identify an active customer. Unchanged replays skip the customer
lookup. Category defaults to `question`, and language defaults
to the customer's language or the company's default. Contact details and body are optional.
The body becomes an internal note.

The import assigns a TradoCraft ticket number and uses the company's default team when
configured. Search the Helpdesk list by source ticket number to find the case. Importing
skips creation rules, emails and SLA scheduling. Imported records use cutover timestamps.
The normal ticket workflow synchronizes SLA timers when, for example, an agent changes
the ticket status.

Each source ticket number is unique within a company. Repeating the original row leaves
the ticket unchanged even after agents edit it. Changed source rows are rejected and exports
contain the original imported values.
