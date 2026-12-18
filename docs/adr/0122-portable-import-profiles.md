# 0122 — Portable import profiles

**Status:** Accepted (API, both wizards). Extends [ADR 0067](0067-data-import-framework.md),
[ADR 0100](0100-import-translations-zone-prices-price-list-items.md),
[ADR 0102](0102-import-row-filters-and-duplicate-keys.md),
[ADR 0103](0103-import-external-references.md),
[ADR 0118](0118-integrator-defined-custom-fields.md) and
[ADR 0119](0119-import-value-transforms-and-lookups.md).

**Context.** To move a company from its previous system an integrator builds, on a test
installation, the custom fields that company needs and one saved mapping per file: which column
feeds which field, how codes are translated, how dates are written, which ids are looked up, which
rows are skipped. That work exists only as rows in the database of the test installation. It has to
reach the production installation, and the next customer who comes from the same system, without
being typed again, and it must be possible to keep it with the customer's project files. It
describes one company's previous system, so it does not belong in the application's repository.

A pack ([ADR 0114](0114-integrator-packs.md)) does carry saved mappings, but it is the whole
configuration of a company: every mapping, with families, zones, configurators and templates, and
loading it updates whatever differs. It does not carry custom-field definitions, and a migration
set-up should be able to travel alone and be imported without touching anything else.

**Decision.** An **import profile** is one JSON document:

```json
{
  "format": "tradocraft-import-profile",
  "version": 1,
  "name": "Legacy migration",
  "exported_at": "2027-01-05T10:00:00Z",
  "mappings": [
    {
      "entity": "customers",
      "name": "Legacy customers",
      "columns": [
        {"column": "Number", "field": "code"},
        {"column": "Payment code", "field": "payment_terms_days",
         "translate": {"values": [{"from": "A", "to": "30"}], "otherwise": "error"}},
        {"column": "Region", "field": "cf_service_region"},
        {"column": "Old id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"}
      ],
      "filters": [{"column": "Archived", "op": "equals", "value": "yes"}],
      "on_duplicate": "last",
      "match_on": "external_id"
    }
  ],
  "custom_fields": [
    {"entity": "customer", "key": "service_region", "kind": "choice",
     "labels": {"en": "Service region"},
     "options": [{"value": "north", "labels": {"en": "North"}}],
     "sort_order": 0, "active": true}
  ]
}
```

1. **What is in it.** `mappings`: each mapping stated in full, in the shape a pack uses
   (`PackMapping`): the pairs with their transforms and fixed values (`ColumnPair`), the row
   conditions, the duplicate rule and how rows are matched. `custom_fields`: definitions in the
   shape of the body that creates one. `name` (1 to 100 characters), `exported_at` and an optional
   `warnings` list written by the export, which an import ignores.
2. **What is not in it.** No ids, no company, no user, no timestamps of the rows, no data rows
   and no file contents. Nothing in a profile says where it came from.
3. **Strict reading.** The format and the version are read before the shape: a profile of a newer
   version is refused with a message that names the version, whatever else it holds, and never
   half-applied. After that every key must be known, at every level (`deny_unknown_fields`). The
   definition in a profile has its own type with conversions that name every field of the core
   type, so the two cannot drift apart without a compile error. Limits: 8 MiB, 100 mappings, 500
   definitions; a mapping (entity and name) or a definition (entity and key) listed twice is
   refused.
4. **Export.** `POST /imports/profiles/export` with `{mapping_ids, name?}` answers the profile as
   indented JSON (a download named `<name>.import-profile.json`). It holds the chosen mappings, by
   entity and name, and exactly the definitions their columns name as `cf_<key>`, whether the field
   is fed by a file column or by a fixed value. A column whose field has no definition (it was
   deleted since), or an inactive one, is a line in `warnings` and not a refusal. A mapping of
   another company is a 404.
5. **Import.** `POST /imports/profiles/import` with `{profile, dry_run, on_existing_mapping}`
   answers a report: per custom field `{entity, key, action, detail}`, per mapping `{entity, name,
   action, exists, problems}`, a list of `warnings`, the number of `conflicts` and `applied`.
   - **All or nothing.** One transaction. With one conflict nothing is stored, `applied` is false
     and the report says why; the items that would have been fine keep their `would_…` action. The
     answer is 200 in both cases, because the report is the answer.
   - **Custom fields.** A missing definition is created (`would_create`, then `created`). An
     existing one is **never altered**: with the same kind it is `unchanged`, `detail` names what
     differs (labels, sort order, active, options), and options the profile has and the existing
     choice lacks are a warning that lists them. Another kind is a `conflict`. An existing
     definition that is inactive while a mapping of the profile uses it is a `conflict` (reported
     on the mapping when the profile does not list the field). A definition that is not valid is a
     `conflict`.
   - **Mappings.** Each is checked with the rules of the endpoint that saves one, against the
     target installation: unknown entity or field, transforms, a lookup into an entity without
     external references, conditions, matching. A mapping for an entity whose module is switched
     off for the company is a problem too. All problems of a mapping are listed and make it a
     `conflict`. A mapping that is stored already and equal is `unchanged`. One that is stored and
     differs follows `on_existing_mapping`: `replace` (`would_replace`, `replaced`), `skip`
     (`skipped`) or `error`, the default (`conflict`). `exists` tells a screen that there is
     something to choose.
   - **Warnings** do not stop an import: missing options, and a mapping that names a custom field
     which neither the profile nor the company defines (a run refuses that column until the field
     exists).
   - **Dry run.** `dry_run: true` reports the same actions and stores nothing.
6. **Permissions.** Both endpoints need `imports.admin`, as the mappings do. An import that would
   create a definition also needs `custom_fields.admin`, for a dry run too (403 naming the
   permission). An export that includes definitions needs `custom_fields.admin` or the read
   permission of their entity, as the list of definitions does.
7. **Audit.** Each created definition and each created or replaced mapping records its usual
   event; an import that was applied adds one event `import_profile` `imported` with the name of
   the profile and the counts. An export records nothing.
8. **Screens.** In both wizards, next to the saved mappings: **Export profile…** (a checklist of
   the saved mappings of every entity and a name) and **Import profile…** (choose the file, read
   the report of the check, choose what happens to stored mappings that differ, import). The
   screens keep the stored mappings by default (`skip`) and never send `error`.

**Consequences.** A migration set-up is a file the integrator owns. Importing a profile twice
changes nothing. An import cannot damage a company's own definitions, at the price that a field
which differs has to be aligned by hand when the profile's mappings need it. The contract gains
`ImportProfile`, `ProfileCustomField`, the two request bodies and the report; `profile` in the
import request is a plain object in the contract, because the server must be able to read the
version of a document it does not understand.

**Deferred.**
- Reference data the mappings may rely on (price zones, price lists, product families, VAT
  regimes) is not in a profile: it is configuration, which a pack carries, or data.
- Profiles are not signed and carry no checksum; whoever imports one trusts the file as they trust
  a spreadsheet.
- The repository holds no library of profiles for particular systems, and will not: a profile
  describes a company's previous system and is kept with that company's project.
- Updating an existing definition from a profile (labels, added options) on request.
