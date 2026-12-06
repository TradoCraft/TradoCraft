# Document templates

**Purpose.** Change the layout of printed documents (quotation, order confirmation, delivery note, price list and others) to the customer's house style.

Documents are PDF files made by [Typst](https://typst.app) from the templates in the repository folder `templates/`. The API prepares all data and formats every amount and date; a template only lays text out and never calculates ([ADR 0009](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0009-pdf-with-typst.md)).

## The templates

| File in `templates/` | Document | Data comes from (named in the template's first lines) |
|---|---|---|
| `quotation.typ` | Quotation | `crates/sales/src/pdf.rs` |
| `order_confirmation.typ` | Order confirmation | `crates/sales/src/order_doc.rs` |
| `delivery_note.typ` | Delivery note | `crates/delivery/src/pdf.rs` |
| `price_list.typ` | Printable price list | `crates/documents/src/price_list.rs` |
| `customer_invoice.typ` | Customer invoice and credit note | not named in the template |
| `production_order.typ` | Production order (shop-floor traveller, no cost on it) | `crates/production/src/pdf.rs` |
| `report.typ` | User-defined report | `crates/reports/src/pdf.rs` |
| `service_report.typ` | Field service report | `crates/fieldservice/src/report.rs` |

The files are read by their name: the renderer opens `<TEMPLATE_DIR>/<name>.typ`. Keep the file names.

## Prerequisites

- The `typst` program. The backend image contains it at `/usr/local/bin/typst`. Without Docker, install Typst and set `TYPST_BIN` if it is not on `PATH`.
- A copy of the `templates/` folder (from the repository or from the release you run) that you may edit. Match the copy to the version you run: the data a template receives changes between releases, and a template that uses a field the API no longer sends fails to render.
- Knowledge of the Typst language. Not documented yet: a list of the fields of each `data.json`. Read the Rust file named in the first lines of the template (for example `crates/sales/src/pdf.rs` for quotations), or the data the template already uses.

## Steps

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
