# 0118 — Integrator-defined custom fields

**Status:** Accepted (the API, the importer, the exporter and the screens of the web UI and of the
app are implemented). Extends
[ADR 0067](0067-data-import-framework.md), [ADR 0073](0073-concurrent-edit-protection.md) and
[ADR 0103](0103-import-external-references.md).

**Context.** An integrator who moves a company from another system meets columns that belong to
that company only: a service region, a maximum weight, a "price on request" flag of the old
catalogue. They must not become fields of the core model, which would grow with every migration and
mean nothing to the next company, but the company wants them stored, edited, imported again and
exported. The core records differ in how they are shared: customers, contacts and products are
shared between the companies of an installation, suppliers belong to one company. So whatever
holds the definitions and the values has to be per company even where the record is not.

**Decision.**

**1. Definitions.** An administrator defines custom fields per company for four entities:
`customer`, `contact`, `supplier` and `product`. `core.custom_field_definitions (id, company_id,
entity, key, labels, kind, options, sort_order, active, …)`, unique on `(company_id, entity, key)`.
The `key` is snake_case (a lowercase letter, then lowercase letters, digits and `_`, at most 64
characters) and is the name in the API, in an import file and in an export. `labels` is an object
by ISO 639-1 language code with at least one label. The `kind` is `text`, `number`, `boolean`,
`date` or `choice`; a choice has 1 to 200 options `{value, labels}` with unique values (the labels
of an option may be empty, a client then shows the value). A definition is retired with `active:
false`: its stored values stay readable, no new ones are accepted. The entity, key and kind cannot
change once a record of the company holds a value for the key; an option that a record uses cannot
be removed; a definition in use cannot be deleted (409, deactivate it instead). Endpoints
`GET /custom-field-definitions?entity=` (whoever may read the entity, because the record screens
need the definitions; `custom_fields.admin` is enough for every entity, so an administrator
without, say, `customers.read` can still list what they administer), `POST`, `PUT /{id}`, `DELETE /{id}` with the new permission
`custom_fields.admin` (roles `admin` and `deployer`, always on like `imports.admin`).

Value writes and definition changes are serialised by one transaction-level advisory lock per
company: a transaction that writes values (the API `PUT`, an import) takes it shared before it
reads the definitions and keeps it to the commit, a change or delete of a definition takes it
exclusively before it looks at what is stored, so whoever commits first is seen by the other (the
change finds the field in use, or the writer validates against the changed definition); it is the
first lock of every transaction, so it cannot deadlock. The guarantee holds only while every
writer of values takes part; the API and the import worker ship together, and no earlier release
writes custom values, so no older writer exists. A later change to this protocol must have the
old workers stopped before the new API takes traffic.

**2. Values in a side table.** `core.custom_field_values (company_id, entity, record_id, values,
version, updated_by, updated_at)`, primary key `(company_id, entity, record_id)`, modelled on the
external references: no foreign key to the record (the entities live in their own schemas), one
row per record and company holding the object `{key: value}`. A column on the record would be
shared by every company that shares the record; a side table keeps each company's values and
definitions apart, so two companies can define the same key with other kinds on the same customer
and never see each other's values. The row has a `version` (the trigger of ADR 0073) so two editors
do not overwrite each other.

**3. Values have their own endpoints.** `GET` and `PUT /custom-fields/{entity}/{record_id}`; the
body of the `PUT` is `{values: {key: value}, expected_version}`. They need the entity's own read
and write permission (`customers.read`/`customers.write` for a customer, `customers.read` and
`contacts.write` for a contact, `purchasing.read`/`purchasing.write`, `products.read`/
`products.write`) and a record that exists (a supplier of the caller's company). The values are
**not** part of the record's own `GET`/`PUT`: a client that saves a whole record, an old client, a
script or an integration therefore cannot wipe them by leaving them out. The `PUT` changes the keys
it names and leaves the others; a JSON null or an empty string clears a key; a key without an
active definition is refused (422) with every other problem of the body. Each change is audited
(`custom_field_values`/`updated`, with the entity and the changed keys, not the values).

**4. One reader of values.** `validate_value(definition, raw)` is the only place that reads a
value; the API hands it typed JSON, the importer the text of a cell. Stored form: `text` a trimmed
string (at most 2000 characters); `number` a **string** with the normalised decimal (`"12.5"`, `,`
or `.` accepted on the way in, so no precision is lost between JSON, the database and a
spreadsheet; an unquoted JSON number is accepted only when it is a whole number or a fraction of
at most 15 significant digits without exponent that is, digit for digit, the token sent (the
endpoint reads the raw tokens), otherwise 422 asks for a string, because JSON parsing would have
rounded it); `boolean` a JSON boolean (the words of the importer: `true/false/1/0/yes/no/y/n`);
`date` a string in exactly the canonical form `YYYY-MM-DD`; `choice` the `value` of an option.
Labels, option values and text values must not contain a NUL character (Postgres jsonb cannot
store it). A record holds at most 200 values; an import checks the merged count while planning
(a replacement or a cleared value does not add to it) and reports the row. The `version` of the
values is 0 while the record has no stored row, which differs from an empty object: a client
echoes the returned version as `expected_version` even when `values` is empty; a lost race for
the first values is `record_changed` (409) when the request sent a version, and an import plans
again.

**5. The importer: the `cf_<key>` family, handled by the engine.** `Importable::CUSTOM_FIELDS`
(default none) names the custom-field entity; customers, contacts, suppliers and products set it.
`ImportDescription.custom_fields` carries it (null for the other entities), which is how a mapping
screen knows. For such an entity the fields of a file or a mapping include `cf_<key>` for any key
of the shape of a key, like the existing per-language and keyed families, in the mapped and in the
header-named path alike; an entity without custom fields still rejects `cf_*`, and no column of an
entity starts with `cf_` (a test guards it). The engine does the rest for every entity alike,
the entities' own `plan_row` never sees a custom column:

* the company's active definitions are loaded once per run; a `cf_<key>` column without an active
  definition is a header error naming the column (nothing is read);
* each cell is checked by `validate_value`; a bad cell is a row error on its column; the run is
  all-or-nothing as ever;
* like the other optional columns, an empty cell clears the value and a column the file does not
  have leaves the stored value alone;
* a row whose record is unchanged but whose custom values differ is counted as **updated** and
  only the values are written (no needless rewrite of the record or its audit event); a row where
  nothing differs stays **unchanged**; a dry run counts the same and writes nothing;
* the values are written in the run's transaction, after the record, with one audit event per
  record (the source of the file and the job, like the other events).

**6. The exporter.** After the entity's own export, the engine appends one column `cf_<key>` per
**active** definition of the exporting company, ordered by `sort_order` and key, with the stored
values (numbers and booleans as typed cells, the rest as text). An entity supplies the ids of its
rows (`ExportTable::with_record_ids`) for this; nothing else. An export imports back as unchanged.

**7. Screens (part of this decision, not of the first commit).** Administration gets a section to
define the fields (`custom_fields.admin`); the customer, contact, supplier and product screens
show an "Additional fields" section of the active definitions in the user's language (and the stored
values of retired ones, read-only), saved through the values endpoint with the version; the
mapping screen offers `cf_<key>` for each active definition of an entity whose description has
`custom_fields`. The web UI has no contact editor, so a contact row of the customer's Contacts panel
gets an action that opens the section for that contact (shown only when the company defines contact
fields). The app shows the section below the details of a contact in its contact form
(an existing contact only), below a customer, a supplier (screen) and a product (screen), and offers
the `cf_<key>` fields in the field list and the fixed-value dialog of its import wizard, where a saved
mapping that names a field no longer defined is told so and sets that column to Ignore. Both import wizards also
create a definition from a column left on Ignore, one or several at a time, through the same
`POST /custom-field-definitions` (`custom_fields.admin`), with the key, label and kind proposed from
the header and the column's values, and pair the column with it.

**Consequences.** Company-specific columns have a home that is generic, per company, validated
and audited, and they survive re-imports. The cost is that a custom value is not a column of the
record: it is read and saved with a second request, and the record's own list and search know
nothing about it.

**Deferred.** Filtering, sorting and searching lists by a custom field; custom fields on other
entities (documents, orders, tickets); a custom field in a printed document or a report; carrying
definitions in an integrator pack (ADR 0114); a value that refers to another record; per-role
visibility of a field.
