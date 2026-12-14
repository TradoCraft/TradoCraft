# 0115 — Document templates of a company, in the database and in a pack

**Status:** Accepted and implemented (extends [ADR 0009](0009-pdf-with-typst.md) and
[ADR 0113](0113-integrator-packs.md), which named document templates as the next kind of item
in a pack)

**Context.** Documents are made by Typst from the files `<TEMPLATE_DIR>/<name>.typ`
(ADR 0009). An integrator who gives a customer its own quotation layout had to copy the folder,
mount it into the API, the worker and the portal server, and restart them. That is work on the
host, outside what a pack (ADR 0113) or an access key (ADR 0114) can reach, and one folder
serves every company of the installation. The layout of a customer's documents is
configuration like its attributes and configurators, and should travel the same way.

**Decision.**

1. **A company can have its own source for a template.** The table `core.document_templates`
   holds one row per company and template name with the Typst source. The names are the
   shipped ones: `customer_invoice`, `delivery_note`, `order_confirmation`, `price_list`,
   `production_order`, `quotation`, `report`, `service_report`. A company cannot add a
   document of its own kind this way; it changes how an existing one looks.

2. **The renderer asks per document.** Whoever makes a PDF first reads the company's own
   templates (`Templates::for_company`) and hands them to the renderer. For a name the company
   has its own source for, that source is the template; for every other name it is the file in
   `TEMPLATE_DIR`, as before. The API and the worker read the same table, so a company's
   template needs no mount and no restart, and a change counts from the next document.
   Everything else of ADR 0009 stays: the template gets `data.json` and `labels.json`, the
   API formats every amount and date, and Typst runs in a temporary folder as its root with
   a time limit.

3. **Endpoints**, all with `imports.admin`:

   | Call | Does |
   |---|---|
   | `GET /document-templates` | the eight names, and for each whether the company has its own, since when and by whom |
   | `GET /document-templates/{name}` | the source in use: the company's own, or the shipped file (the starting point for an own one) |
   | `PUT /document-templates/{name}` | stores `{"source": "..."}` as the company's own |
   | `DELETE /document-templates/{name}` | gives the company's own up; the shipped file counts again |

   A source is plain text of at most 256 KiB. Storing and giving up are audit events
   (`document_template`: `created`, `updated`, `deleted`).

4. **In a pack**: the ninth section, loaded last.

   ```json
   "document_templates": [
     { "name": "quotation", "lines": ["#let d = json(\"data.json\")", "#set page(paper: \"a4\")", "..."] }
   ]
   ```

   The source is written as its lines, joined with a line feed when loaded, because JSON has
   no multi-line text and a template as one string would be one unreadable line in the
   integrator's repository. A template is found again by `name`; the same source is
   `unchanged`. The section needs `imports.admin` only, which every pack load needs anyway.
   `GET /packs/export` writes the company's own templates, never the shipped files.

5. **A pack removes nothing**, as before: a template taken out of the pack stays. Returning to
   the shipped layout is `DELETE /document-templates/{name}`.

6. **A screen**, under Administration → Document templates in the app and the web interface
   (`imports.admin`): the list of the eight documents with whose template is in use, and an
   editor for the source of one. It saves the text as the company's own template, takes the
   text from a `.typ` file, downloads it, and returns to the shipped template after a
   confirmation. It is a plain text field without highlighting.

7. **Preview with sample data.** `POST /document-templates/{name}/preview` takes
   `{"source": "..."}` and answers a PDF of a sample document made with that source
   (`imports.admin`; `?language=nl` chooses the labels, English when left out). Nothing is
   stored and nothing of the company's documents is read: the data is an invented document
   per template, the same for every company, kept as `crates/documents/samples/<name>.json`
   and built into the program. Only the labels are the company's. Wherever a document shows a
   picture (product picture, logo, photo, signature) the sample names one grey placeholder. A
   mistake in the source is answered with 422 and what Typst said. The screens have a
   **Preview** button that saves this PDF.

   Sample data was chosen over the data of a real document because it needs no record to
   exist, asks for no permission on customers or orders, and shows every part of a layout
   (remarks, pictures, discounts, a second VAT line) that one real document may lack. A test
   renders every shipped template with its sample in two languages, so a sample cannot fall
   behind the fields the shipped template reads.

**Consequences.**

- A source is not compiled when it is stored; the preview is the check, and it is a choice.
  A mistake that is stored anyway shows when the first document of that kind is made: the request is refused (422) with what Typst said about the template,
  until the template is corrected or given up. A failing shipped template stays an internal
  error. Storing does not refuse a source the preview fails on, because the sample
  is not every document: a pack must be loadable where Typst is not installed, and the load
  stays a matter of the database alone.
- A company's template is bound to the data of the release it was written for, like a copied
  folder was. After an upgrade, compare it with the shipped file of the new release.
- A template runs with Typst's rights inside the temporary folder: it reads the files put
  there and nothing else of the host. Whoever may store one can change what the company's
  documents say, which is why it needs `imports.admin` and is audited.
- Images cannot be stored with a template yet. A logo has to be drawn in Typst or come with
  the data.

**Not decided here.**

1. Files next to a template (logo, fonts).
2. Previewing with the data of a real document, or in the browser without a download.
