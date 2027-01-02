# Document templates

**Purpose.** Change the layout of printed documents (quotation, order confirmation, delivery note, price list and others) to the customer's house style.

Documents are PDF files made by [Typst](https://typst.app) from the templates in the repository folder `templates/`. The API prepares all data and formats every amount and date; a template only lays text out and never calculates ([ADR 0009](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0009-pdf-with-typst.md)).

## The templates

| File in `templates/` | Document | Data comes from (named in the template's first lines) |
|---|---|---|
| `quotation.typ` | Quotation | `crates/sales/src/pdf.rs` |
| `order_confirmation.typ` | Order confirmation | `crates/sales/src/order_doc.rs` |
| `delivery_note.typ` | Delivery note | `crates/delivery/src/pdf.rs` |
| `packing_slip.typ` | Packing slip of each package of a delivery note | `crates/delivery/src/packing_docs.rs` |
| `package_labels.typ` | Package labels: address, package number and SSCC | `crates/delivery/src/packing_docs.rs` |
| `labels.typ` | Labels for locations, lots, serial units and products | `crates/inventory/src/labels.rs` |
| `price_list.typ` | Printable price list | `crates/documents/src/price_list.rs` |
| `customer_invoice.typ` | Customer invoice and credit note | `crates/finance/src/billing_routes.rs` |
| `customer_statement.typ` | Customer statement: what a customer owes on a day | `crates/finance/src/statements.rs` |
| `financial_report.typ` | Financial reports: trial balance, profit and loss, balance sheet, VAT, general ledger, journals | `crates/accounting/src/report_export.rs` |
| `production_order.typ` | Production order (shop-floor traveller, no cost on it) | `crates/production/src/pdf.rs` |
| `report.typ` | User-defined report | `crates/reports/src/pdf.rs` |
| `service_report.typ` | Field service report | `crates/fieldservice/src/report.rs` |

The files are read by their name: the renderer opens `<TEMPLATE_DIR>/<name>.typ`. Keep the file names.

There are two ways to change a template. **Per company, through the API or a pack** (below) needs nothing on the host and is the way for an integrator. **For the whole installation, with your own folder** (the steps further down) replaces the shipped files for every company.

## A company's own template

A company can have its own source for any of these templates ([ADR 0116](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0116-company-document-templates.md)). It is kept in the database and used for that company's documents in place of the file, by the API and the worker alike, from the next document on. No mount, no restart. Changing it needs the permission `imports.admin` (roles Administrator and Deployer).

**On screen.** Open **Administration → Document templates**, in the app or the web interface. The list shows for each document whether the shipped template or the company's own is in use.

1. Press **Edit** next to the document. The editor shows the source in use; for a document without an own template that is the shipped one, your starting point.
2. Change the source, or take it from a `.typ` file you edited elsewhere (**Take from a file**). **Download** saves what is in the editor as a file, for your repository.
3. Press **Preview**. You get a PDF of a sample document made with what is in the editor; nothing is saved yet. A mistake in the source is shown instead, with what Typst said and the line (`main.typ:12:4` is line 12, column 4).
4. Press **Save as the company's template**. The next document of that kind is made with it.
5. Make a real document of that kind too and look at the PDF: it can hold data the sample lacks. The source is not checked when it is saved: a mistake shows when the document is made, as a message that names the template and repeats what Typst said.
6. **Use the shipped template again** removes the company's own template. It cannot be brought back from the screen, so download it first if you may need it.

**With the API**, for scripts and for a service account:

1. Fetch the template in use as your starting point (`jq` takes the source out of the answer):

   ```bash
   curl -sS --fail-with-body "$API/api/v1/document-templates/quotation" -H "Authorization: Bearer $ACCESS_KEY" | jq -r .source > quotation.typ
   ```

2. Edit `quotation.typ`, then store it:

   ```bash
   jq -Rs '{source: .}' quotation.typ | curl -sS --fail-with-body -X PUT "$API/api/v1/document-templates/quotation" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" --data @-
   ```

3. To try a source before storing it, ask for a preview with sample data (add `?language=nl` for another language of the labels):

   ```bash
   jq -Rs '{source: .}' quotation.typ | curl -sS --fail-with-body -X POST "$API/api/v1/document-templates/quotation/preview" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" --data @- -o preview.pdf
   ```

   Make a document of that kind after storing and look at the PDF. The source is not checked when it is stored: a mistake shows as an error when the document is made. Do this on a test environment first ([[Environments-and-Testing]]).
4. To return to the shipped layout: `curl -X DELETE "$API/api/v1/document-templates/quotation" ...`. `GET /api/v1/document-templates` lists which templates the company has of its own.

In a pack ([[Integrator-Guide]]) the same templates are the section `document_templates`, each with its `name` and its source as `lines`; an export of the installation writes them in that form:

```json
"document_templates": [
  { "name": "quotation", "lines": ["#let d = json(\"data.json\")", "..."] }
]
```

A template of at most 256 KiB of text is accepted. Images cannot be stored with it yet. After an upgrade, compare your template with the shipped file of the new release: the data a template receives can change.

## Prerequisites

- The `typst` program. The backend image contains it at `/usr/local/bin/typst`. Without Docker, install Typst and set `TYPST_BIN` if it is not on `PATH`.
- A copy of the `templates/` folder (from the repository or from the release you run) that you may edit. Match the copy to the version you run: the data a template receives changes between releases, and a template that uses a field the API no longer sends fails to render.
- Knowledge of the Typst language. For the fields of each `data.json`, read the sample the preview uses: `crates/documents/samples/<name>.json` in the repository (for example `quotation.json`). It is a typical document with invented data; a field the shipped template does not read may be missing from it, so the Rust file named in the first lines of the template (for example `crates/sales/src/pdf.rs` for quotations) stays the full list.

## Steps for your own folder

1. Copy the folder:

   ```bash
   cp -r templates /srv/tradocraft/templates
   ```

2. Point every program that renders documents at the copy. The setting is `TEMPLATE_DIR` (default `templates`; the Docker image sets `/app/templates`). The staff API, the worker (PDF reports in scheduled report mails) and the portal server all read it, so set it for all three. With Docker Compose, mount the folder into the containers and add the variable to the `environment` of `api`, `worker` and `portal-api`:

   ```yaml
       environment:
         TEMPLATE_DIR: /app/custom-templates
       volumes:
         - /srv/tradocraft/templates:/app/custom-templates:ro
   ```

3. Restart the programs once so they see the new `TEMPLATE_DIR`:

   ```bash
   docker compose up -d
   ```

4. Edit the `.typ` files in your copy. The template is read again for every document, so later edits need no restart.
5. Keep your copy in version control and compare it with `templates/` of each new release before you upgrade ([[Upgrading-and-Verifying-Releases]]).

## Languages and wording

- Each template reads its fixed words (such as "Invoice", "Quantity", "Page") from `labels.json`, which the renderer writes next to `data.json` in the document's language. Do not write words into the template when a label exists.
- The labels come from a translation catalogue: shipped files in `crates/core/i18n/documents/` (`nl`, `fr`, `en`, `de`, `es`; English is complete and is the template for translators), with the company's own entries layered on top. A missing text falls back to English. Any ISO 639-1 language can be added by an administrator without changing code ([[Translations-and-Languages]], [ADR 0101](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0101-open-content-and-interface-languages.md)).
- The price list template is the exception: it gets its labels and group titles inside `data.json` (`d.labels`), chosen per list and language ([[Prices-and-Price-Lists]]).
- Amounts are written in Belgian notation (`1.234,56`) and dates as `dd/mm/yyyy` by the API. A template cannot change this.

- A customer invoice prints the account to pay to and the payment reference: `payment_iban` and `payment_reference` in `data.json`, both empty when the invoice has none. Your own copy of `customer_invoice.typ` keeps working but does not print them until you take over that block from the shipped template.

## Verify

1. In the app, create a quotation, an order confirmation or a delivery note and open the PDF. A quotation that is still a draft carries a "draft" watermark; a planned delivery note a "preview" watermark. These come from the template, so seeing them shows your template was used.
2. Make a visible change (for example a different accent text) in the copy and generate the document again to confirm that the copy, and not the shipped template, is in use.
3. Check the document in each language the customer uses.

## Common problems

| Symptom | Cause and fix |
|---|---|
| The PDF is not created and the error says `reading template <path>` | `TEMPLATE_DIR` is wrong, the folder is not mounted in that container, or the file name changed. Each program needs its own mount. |
| The error says `typst failed:` followed by a message | A Typst error in your template, or a field the template uses is not in the data. The message names the line. Compare with the shipped template of the same release. |
| The error says `running typst` | `typst` is not found. Set `TYPST_BIN`. |
| `typst timed out` | Rendering takes more than 30 seconds, for example because of very large images. |
| Documents of other kinds still look the old way | The folder lacks that file, or another program (worker, portal server) still has the old `TEMPLATE_DIR`. |
| Reports in scheduled mails use the old layout | The worker was not given `TEMPLATE_DIR`. |

Related: [[Environments-and-Testing]] (try a layout in a test environment first), [[Administrator-Guide]].
