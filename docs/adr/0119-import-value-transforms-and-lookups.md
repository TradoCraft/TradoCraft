# 0119 — Import: value transforms and lookups in a mapping

**Status:** Accepted (extends [ADR 0100](0100-import-translations-zone-prices-price-list-items.md),
[ADR 0102](0102-import-row-filters-and-duplicate-keys.md) and
[ADR 0103](0103-import-external-references.md))

**Context.** A file from another system uses that system's own codes and formats: a payment
condition code instead of a number of days, a list name instead of a zone code, language names
instead of ISO codes, dates such as `31/12/2026`, and, in a contacts or prices file, the other
system's id of the customer or product instead of our code. Until now the file had to be edited
in a spreadsheet first.

**Decision.** A mapping pair that reads a file `column` may carry one optional transform. The
keys live on `ColumnPair`, so a saved mapping and a job store them in the existing `columns`
jsonb (no migration). A pair with a fixed `value` takes none. At most one of `translate` and
`lookup` per pair, and `date_format` is not combined with either (422 when saving a mapping or
creating a job). `ColumnPair` and the transform types refuse unknown keys, so a mistyped key is a
422 and not a silently ignored transform.

1. `translate: {values: [{from, to}], otherwise: keep|empty|error}`. A cell is compared to `from`
   trimmed and without regard to case; a match gives `to` exactly. An empty `from` matches an
   empty or blank cell (a default for blanks). `otherwise` (default `keep`) applies to non-empty
   cells that match nothing: keep them, clear them, or give a row error naming the column and the
   value. Limits: 1 to 500 entries, `from` at most 200 and `to` at most 1000 characters, no
   duplicate `from` (trimmed, case-insensitive).
2. `date_format`: a pattern of `YYYY`, `YY` (00-69 is 20xx, 70-99 is 19xx), `MM`, `M`, `DD`, `D`,
   separators (any character that is not an ASCII letter, digit, `[` or `]`) and, at the end
   only, `[time]`, which allows and drops a time of day (a space or `T`, then `HH:MM[:SS[.f]]`).
   Year, month and day appear once each; `M` and `D` must not touch another number. The cell is
   rewritten as `YYYY-MM-DD`; a date that does not exist (31/02) or text that does not match is a
   row error on the column. Spreadsheet date cells pass through untouched.
3. `lookup: {entity, source}`: the cell holds the id the other system gave to a record of
   `entity` (an import entity that keeps external references) under the label `source`. It is
   replaced by that record's import key through `core.external_refs` of the same company. An
   unknown id (or a record with no usable key, such as a contact without e-mail) is a row error on the column naming the id; an empty
   cell stays empty. The job needs the read permission of the target entity, because the keys of
   its records are exposed to the file. So that `source` need not be remembered,
   `GET /external-refs/sources?entity=` lists the sources in use for an entity in the caller's
   company with the number of references of each (by source, the first 200; the entity's read
   permission), and both wizards suggest them.

**Order of operations**, for the inline and the worker path alike and for dry runs: row
conditions on the raw rows (ADR 0102) -> translate / date format while binding -> lookup (initial resolution after binding, then identity and key checks under locks during planning) -> duplicate-key rule -> typed parsing and the entity's
checks in the engine. Transformed values are what the entity, the duplicate
rule and the keys see, so a looked-up field may be a key column (a prices file by the other
system's product id), and two ids that name one record are duplicates.

**Errors.** A row refused by a transform or a lookup is left out of the table and reported with the
other row errors of the run (row, column = the file column of the mapping, message). As with every
row error, a run with errors writes nothing.

**Compatibility.** Jobs with transforms start their stored column array with the version marker
`"transforms-v1"`. Legacy workers cannot decode that array, so they cannot write raw values.
Upgrade workers first and drain transformed jobs before rollback. Exported packs with transforms
use format version 2. Editors send `supports_transforms` to explicitly allow removing all rules.
Job history and error downloads require read access to every lookup target.

**Consequences.** Typical conversions need no spreadsheet editing. The translation list is
bounded, so a very long code list should be imported as data instead. Conditions still compare
raw cells, so they use the codes of the file.

**Deferred.** Joining several columns into one field, and expressions (arithmetic, string
functions).
