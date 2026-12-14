# 0114 — Integrator packs

**Status:** Accepted and implemented (item 3 of what
[ADR 0112](0112-supplier-catalogues.md) left open; machine sign-in is
[ADR 0115](0115-service-accounts-and-access-keys.md))

**Context.** What makes an installation specific is data, not code: attribute definitions
(ADR 0068), product families, saved import mappings (ADR 0067) and configurator definitions
(ADR 0034). Each has its own endpoint and screen, which is right for an administrator and wrong
for an integrator who keeps this configuration in a private repository and has to bring a test
environment, the live system and the next customer to the same state, again after every change.
Doing that by hand cannot be repeated or reviewed. The public version must not contain any
integrator's configuration; it has to offer one way to load it.

**Decision.**

1. **A pack is one JSON document.** `format` is `tradocraft.pack`, `format_version` is 1, and
   `pack` names it with a `code` (stable across versions), a `name` and a free-text `version`.
   Four optional sections follow, each a list of the bodies the existing endpoints take:
   `product_families`, `attribute_definitions`, `import_mappings` and `configurators` (exports
   in the format `tradocraft.configurator`, so a file exported from the builder goes in
   unchanged). Unknown sections are refused, so a misspelt name is not silently skipped. A
   section takes at most 500 items.

   ```json
   {
     "format": "tradocraft.pack",
     "format_version": 1,
     "pack": { "code": "acme-drives", "name": "Acme drives", "version": "2027.03" },
     "product_families": [ { "code": "ACME-DRIVES", "name": "Drives" } ],
     "attribute_definitions": [
       { "key": "acme_shaft_mm", "label": "Shaft", "kind": "number", "unit": "mm" }
     ],
     "import_mappings": [
       { "entity": "products", "name": "Acme catalogue",
         "columns": [ { "column": "Article", "field": "code" },
                      { "column": "Description", "field": "name" } ] }
     ],
     "configurators": [ { "format": "tradocraft.configurator", "format_version": 1,
                          "model": { "code": "ACME-FRAME", "name": "Acme frame" },
                          "definition": { "name": "Acme frame" } } ]
   }
   ```

2. **Loading is an upsert by natural key.** `POST /packs/load` goes through the sections in the
   order above and finds each item again by its key: the code of a family, the key of an
   attribute definition, entity and name of a mapping, the code of a configurator. A missing
   item is created, a different one is updated, an equal one is left alone. Loading the same
   pack twice therefore changes nothing the second time, and a new version of a pack changes
   only what differs. Every item is checked and stored by the code behind its own endpoint, with
   the same rules and the same audit events; a pack cannot do what the endpoints refuse (change
   the kind of an attribute that is in use, for example).

3. **A pack states the whole item.** What an item leaves out gets its default, not the stored
   value. This differs on purpose from saving one mapping, where absent settings keep the stored
   ones for the sake of older clients: a pack is the source, and the same file must lead to the
   same state everywhere.

4. **Configurators are installed as the active revision.** A new configurator gets revision 1,
   active. For an existing one the name, description and translations follow the pack, and when
   the definition differs from the active revision (compared as the engine reads it, so key order
   and spelled-out defaults do not count) a new revision is added and activated; the previous one
   becomes obsolete and saved configurations stay on the revision they were made with, as with
   any activation. The definition must be valid. A configurator that has a draft revision is
   refused: the draft is somebody's unfinished work and the pack does not overwrite it.

5. **All or nothing, with a dry run.** A load runs in one transaction. A refused item (invalid,
   in conflict, a missing permission) is reported and the remaining items are still checked;
   with one refused item nothing is stored and the answer is 422 naming up to ten problems.
   `dry_run=true` stores nothing and always answers 200 with the full report: every item with
   its kind, key, outcome (`created`, `updated`, `unchanged`, `error`) and message. An item that
   occurs twice in a pack is an error.

6. **Nothing is removed.** An item that is no longer in a pack stays in the installation. The
   loader cannot know whether an administrator still uses it, and the endpoints already decide
   what may be deleted or only deactivated. To retire an item, a pack sets `"active": false`
   where the item has that field.

7. **Permissions.** Loading needs `imports.admin`, plus what the parts need: `products.write`
   for families and attribute definitions, `configurator.design` for configurators, and
   `purchasing.read` for a definition that reads purchase prices (ADR 0112, section 4). The role
   `deployer` ([ADR 0115](0115-service-accounts-and-access-keys.md)) has exactly these.

8. **What was loaded.** `core.loaded_packs` keeps one row per company and pack code: name,
   version, the counts of the last load, who and when. `GET /packs` lists them. Every load that
   stored something or found everything in place is an audit event (`pack`, `loaded`).

**Consequences.**

- An integrator's repository holds pack files, and a deployment is a dry run followed by a load.
  The public version contains the loader and no pack.
- Product families are shared by the companies of an installation (they have no company), so a
  family loaded for one company is there for all of them; this is how families already behave.
- The loader lives in `tradocraft-imports`, which now depends on `tradocraft-configurator`. The
  functions it calls (`attribute_definitions::upsert`, `families::upsert`,
  `configurator::routes::install_export`) are the write paths of the endpoints, moved into
  functions that take a connection.

- Both interfaces have a screen for it, Administration, Packs (`imports.admin`): choosing the
  file runs the dry run and shows the report, the problems first; a button loads the pack when
  the report has no problem; the loaded packs are listed below. The screen sends the file as it
  was written and leaves every rule to the endpoint, so the two cannot disagree. For that reason
  the endpoint reads the body itself: a document that is not a pack is refused with 422 and a
  sentence, like a pack with a problem.

- An installation can be written out as a pack: `GET /packs/export?code=&name=&version=`
  answers with every product family, attribute definition and saved import mapping of the
  company and the active revision of every configurator in use (`name` defaults to the code,
  `version` to the day). Loading that file into the company it came from changes nothing; that
  is the test of the export. The answer is indented JSON, each kind ordered by its natural
  key, so two exports compare line by line in a repository. What a pack cannot say is left
  out: a configurator that is switched off or has no active revision. Retired families and
  attribute definitions are in the file with `active: false`. The export takes everything of
  the company, not the items of one loaded pack: TradoCraft does not record which pack an item
  came from. It needs `imports.admin`, `products.read` and `configurator.design` (and
  `purchasing.read` when a configurator reads purchase prices), which the role `deployer` has.
  The Packs screens have a form for it.

**Not decided here.**

1. Machine sign-in for external tools. Decided in
   [ADR 0115](0115-service-accounts-and-access-keys.md): a pack is loaded with the access key of a
   service account that has the permissions above.
2. More kinds of items in a pack. Candidates are price zones and their markups (ADR 0112,
   section 6), baseline item types and match rules (ADR 0068), and document templates. Each
   needs a natural key and an upsert in its own module; the format has room for more sections.
