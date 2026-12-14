# 0114 — Document templates of a company, in the database and in a pack

**Status:** Accepted and implemented (extends [ADR 0009](0009-pdf-with-typst.md) and
[ADR 0112](0112-integrator-packs.md), which named document templates as the next kind of item
in a pack)

**Context.** Documents are made by Typst from the files `<TEMPLATE_DIR>/<name>.typ`
(ADR 0009). An integrator who gives a customer its own quotation layout had to copy the folder,
mount it into the API, the worker and the portal server, and restart them. That is work on the
host, outside what a pack (ADR 0112) or an access key (ADR 0113) can reach, and one folder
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
   confirmation. It is a plain text field: no highlighting and no preview.

**Consequences.**

- A source is not compiled when it is stored. A mistake in it shows when the first document of
  that kind is made: the request is refused (422) with what Typst said about the template,
  until the template is corrected or given up. A failing shipped template stays an internal
  error. Compiling at storage time would need sample data for each of the eight documents;
  an integrator tries a template on a test environment (ADR 0112 already asks for that).
- A company's template is bound to the data of the release it was written for, like a copied
  folder was. After an upgrade, compare it with the shipped file of the new release.
- A template runs with Typst's rights inside the temporary folder: it reads the files put
  there and nothing else of the host. Whoever may store one can change what the company's
  documents say, which is why it needs `imports.admin` and is audited.
- Images cannot be stored with a template yet. A logo has to be drawn in Typst or come with
  the data.

**Not decided here.**

1. Files next to a template (logo, fonts).
2. Checking a template against sample data before it is stored.
