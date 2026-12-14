# Qodo review: crates/products, crates/configurator, crates/engineering

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `crates/products`, `crates/configurator`, `crates/engineering`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### A formula range can crash evaluation

- Level: action_required · Reliability
- Location: `crates/configurator/src/expr/interp.rs:925-926`
- Status: fixed (bd40cc2)

`range(a, b)` computes `(b - a + 1) as usize` with plain `i64` arithmetic before `check_len` enforces `MAX_LIST` (`crates/configurator/src/expr/interp.rs:918-926`). The rest of the language uses checked arithmetic (`interp.rs:370-372`), and the bounds can be any whole number, including `i64::MIN` (`-9223372036854775807 - 1` is valid integer arithmetic, and `as_int` also accepts whole decimals, `crates/configurator/src/expr/value.rs:45-50`). In a debug build `range(0, 9223372036854775807)` panics on the overflow. The workspace `Cargo.toml` sets no `overflow-checks`, so release builds wrap; there, only the full span `range(i64::MIN, i64::MAX)` wraps to 0 and passes the check, and the following `collect` then fails on capacity overflow (a panic) instead of returning a formula error. No panic-catching layer was found in `apps/`, so the panic kills that request's task, not the server. It is real, but the trigger is extreme bounds reaching a `range` call, which a model author writes. Closer to remediation_recommended than action_required. The fix is `checked_sub`/`checked_add` (or an `i128` span) before `check_len`.

Resolution: `range` now computes its length in `i128` before the `MAX_LIST` check, so any bounds give the "at most 10000 elements" formula error instead of an overflow or capacity panic. Test: `extreme_range_bounds_are_errors_not_panics`.

### Quotes can overwrite newer results

- Level: action_required · Correctness
- Location: `crates/configurator/src/routes.rs:1189-1192`
- Status: fixed (a847700)

`quote_configuration` loads the configuration without a lock (`crates/configurator/src/routes.rs:1120`), evaluates it, imports the quotation in a separate transaction, and finally runs `UPDATE configurator.configurations SET quotation_id = $2, result = $3` with no version or `inputs` check (`routes.rs:1190-1195`). If `update_configuration` (`routes.rs:1014-1042`) commits in between, the row ends up holding the new inputs next to the result computed from the old ones, and it links to a quotation built from the old inputs. The quotation stays consistent with itself, because it stores its own copy of the inputs (`routes.rs:1163-1170`). Only the saved configuration is left inconsistent. The race needs two users working on the same configuration at the same time, so remediation_recommended fits better than action_required. Locking the row (`load_configuration(..., true)` in a transaction) or comparing `updated_at` before the final update would close it.

Resolution: `quote_configuration` now loads the configuration with `FOR UPDATE` in a transaction that stays open through evaluation, the import (its own transaction, which does not touch the configuration) and the final update. An edit or a second quote waits, and the quotation, saved inputs and saved result always agree. Test: `a_quote_waits_for_an_edit_and_uses_its_inputs` (holds the row lock in one transaction and commits an edit once the quote is waiting).

### Quotes can use disallowed selections

- Level: action_required · Correctness
- Location: `crates/configurator/src/engine.rs:1167-1170`
- Status: fixed (a847700)

When a pin on an overridable computed value is not in the `options_from` list, `eval_computed` keeps the pinned value, marks it `Stale` and records only a `Warning` (`crates/configurator/src/engine.rs:1157-1180`). `quote_configuration` blocks only `Error` issues (`crates/configurator/src/routes.rs:1129-1140`). ADR 0034 (`docs/adr/0034-configurators.md:107-110`) says this is on purpose for a pin that has gone stale. The code makes no difference between a pin that was allowed when it was set and one that never was, though. A pin submitted with a value outside `options_from` from the start is also kept and quoted. The strict import still refuses unknown or inactive products (`routes.rs:1176-1177`, `crates/sales/src/configured.rs:302`). Pins are set by staff with `ConfiguratorUse`, and the warning is visible to them. Real, but remediation_recommended rather than action_required. Rejecting a pin that has no `calculated` value and is not among the options would cover the case the ADR does not intend.

Resolution: A pin outside the options that records no `calculated` value (so it was never checked against the options) is now an `invalid_value` error, which blocks quoting. A pin that records `calculated` keeps the ADR 0034 stale-pin warning; ADR 0034 now describes both cases. Test: `a_pin_outside_the_options_is_an_error_unless_it_went_stale`.

### Serial assemblies can form loops

- Level: action_required · Correctness
- Location: `crates/engineering/src/serials.rs:565`
- Status: fixed (d5a6225)

`attach_component_in` locks only the parent and child (`crates/engineering/src/serials.rs:565`, `lock` at `:160-169`). It then checks with a recursive query, under READ COMMITTED, that the child is not an ancestor of the parent (`:623-641`). Take units c1 containing p2 and c2 containing p1, with c1 and c2 in stock and without a parent (a built-in unit may still receive components, since only `scrapped` is refused, `:567-572`). Attaching c1 into p1 and c2 into p2 at the same time locks disjoint rows, both ancestor checks pass, and both commit: p1 → c1 → p2 → c2 → p1. No trigger or constraint in `migrations/20261105000006_engineering.sql:56-69` prevents it (the only unique index is one current parent per child). Each link also has to match the parent's BOM revision (`serials.rs:597-612`). BOM cycles are checked only among active revisions (`crates/engineering/src/bom.rs:583`), and units keep obsolete revisions, so the product-level loop the scenario needs is possible but unlikely. Real, very unlikely. A per-company advisory lock around attachments would serialise the check.

Resolution: `attach_component_in` first takes a per-company advisory transaction lock (`engineering.serial_unit_components:<company>`), so attachments run one at a time and the loop check sees every committed link. Test: `concurrent_attachments_cannot_close_a_loop` (one transaction holds the lock with c1 attached into p1, and the API attachment of c2 into p2 waits and then gets a 422).

### Formula work can exceed its budget

- Level: remediation_recommended · Performance
- Location: `crates/configurator/src/tables.rs:225-228`
- Status: fixed (bd40cc2)

The step budget is charged once per expression node (`crates/configurator/src/expr/interp.rs:38-50`, `:186`). `rows()` clones a whole table into a list (`crates/configurator/src/tables.rs:180-182`). `lookup()` scans every row and, for range tables, sorts the matches (`tables.rs:225-270`). Item-table names materialise every item record (`crates/configurator/src/engine.rs:387-395`). Each of these costs one step however large the table is. A formula evaluated per item row over a large lookup table therefore costs rows × items work that the budget does not see. No row cap on lookup tables was found in the crate (only `min_rows`/`max_rows` for item tables, `crates/configurator/src/compile.rs:1109`). Tables are staff-authored, so this is a resource concern, not an exploit.

Resolution: The budget now charges a step per table row for `lookup()` and `rows()` (new `Host::table_len`), and a step per element when a list is read from a name, which covers item tables and list locals. Work that grows with the tables now counts against the 2,000,000-step budget. Test: `table_and_list_work_counts_against_the_budget`.

### Invalid fractions pass formula checks

- Level: remediation_recommended · Correctness
- Location: `crates/configurator/src/expr/types.rs:589-592`
- Status: fixed (bd40cc2)

The type checker only asks for "a number" in the whole-number positions of `range`, `chunks` (`crates/configurator/src/expr/types.rs:589-593`), `pow`'s exponent (`:552-556`) and the digits of `ceil`/`floor`/`round` (`:535-544`). The interpreter requires a whole number there (`int_arg`, `crates/configurator/src/expr/interp.rs:480-490`, used at `:548`, `:597`, `:919`). A literal like `range(1.5, 3)` therefore passes activation (`crates/configurator/src/routes.rs:358`) and fails at every evaluation, with a clear error. Low impact: it is a missed authoring-time check, nothing more.

Resolution: The type checker reports a literal fraction (also negated) in the whole-number positions of `range`, `chunks`, `pow`, `ceil`/`floor`/`round` and `pad`. Computed arguments are still checked at run time, because a decimal like `4.0` counts as whole there. Test: additions to `type_checker_reports_mistakes_with_positions`.

### Incomplete lookups pass formula checks

- Level: remediation_recommended · Correctness
- Location: `crates/configurator/src/expr/types.rs:437-439`
- Status: fixed (bd40cc2)

For a record literal, the `lookup()` check reports unknown keys but not missing ones (`crates/configurator/src/expr/types.rs:437-450`). At run time `Table::lookup` fails with "needs key …" for any key the record leaves out (`crates/configurator/src/tables.rs:217-220`, `:253`). A definition with an incomplete key record activates and then produces an `evaluation_error` every time. Same kind of issue as the previous finding: the runtime error is clear and blocks quoting, so impact is low.

Resolution: For a record literal, the `lookup()` check now also reports keys the table needs but the record leaves out, including a range table's range key. Test: additions to `type_checker_reports_mistakes_with_positions`.

### Suggestions can include blocked items

- Level: remediation_recommended · Correctness
- Location: `crates/products/src/relations.rs:297-300`
- Status: fixed (b5fe388)

`conflicts_of` treats any `incompatible` rule as symmetric (`forward(x, y) || forward(y, x)`, `crates/products/src/relations.rs:248-251`). The suggestion filter uses `matches_pair(r, member, candidate)` (`:297-300`), which honours direction for one-way rules (`:230-232`). With a one-way rule A incompatible B and B in the set, A is not filtered out: it gets suggested, and once added it is immediately reported as a conflict. ADR 0027 says direction matters for suggestions (`docs/adr/0027-product-relations.md:27-28`), but it also promises that a product an `incompatible` rule excludes next to a set member is never suggested (`:33-34`). The current behaviour contradicts the user-visible outcome. The fix is to use the symmetric test in `clashes` as well.

Resolution: The suggestion filter now uses the same direction-free test as conflicts (`either_way`), so no rule can suggest a product that would be reported as a conflict once added. Test: `one_way_incompatible_rule_blocks_suggestions_both_ways`.

### Price exports can mix old and new data

- Level: remediation_recommended · Correctness
- Location: `crates/products/src/price_lists.rs:2097-2100`
- Status: fixed (b5fe388)

`render_price_list` reads the list (`valid_from`, settings), the zone and languages, the export profile and the company on the plain connection (`crates/products/src/price_lists.rs:2052-2093`). Only after that does it open the REPEATABLE READ snapshot for groups, items, translations and prices (`:2097-2174`). An edit committing in between yields a document whose effective date or chapter selection is older than its items and prices. The code comment at `:2094-2096` says everything comes from one snapshot, which is not quite true. The window is small. Moving the earlier reads inside the transaction fixes it.

Resolution: `render_price_list` opens the REPEATABLE READ, READ ONLY transaction right after acquiring the connection. The list, zone, export profile, company and logo are now read in the same snapshot as groups, items and prices. No regression test: there is no deterministic way to commit between the reads now that they share one snapshot. The existing price-list tests cover the rendering.

### Deleted media still occupies storage

- Level: remediation_recommended · Reliability
- Location: `crates/products/src/media.rs:430-432`
- Status: fixed (b5fe388)

`delete_media` removes only the `products.media` row (`crates/products/src/media.rs:430-434`). The `core.files` row created by `record_staged_media` stays. The worker's blob sweep only removes blobs that no `core.files` row references (`crates/core/src/blob_store.rs:216-219`, `apps/worker/src/main.rs:345-353`), and the generic `release_files` cleanup is only called for chatter files (`crates/chatter/src/cleanup.rs:63-95`). So the blob of every removed picture or video (up to 64 MB) is kept for good. Other modules delete their `core.files` rows explicitly (for example `crates/fieldservice/src/extras.rs:515`). The id-reuse refusal Qodo mentions (`media.rs:162-172`) is a minor side effect.

Resolution: `delete_media` now deletes the item's `core.files` row (scoped to the company that owns the media) in the same transaction and removes the blob after commit. If that removal fails, the worker's orphan sweep handles it. The tenant-scan allowlist entry for the media delete was dropped because the statement now names `company_id`. Test: `deleting_an_item_frees_its_file_and_blob`.

### Merging large quantities can crash evaluation

- Level: informational · Reliability
- Location: `crates/configurator/src/engine.rs:1532-1533`
- Status: fixed (bd40cc2)

`add_quantities` uses `Decimal +=` (`crates/configurator/src/engine.rs:1532-1537`), which panics on overflow. Line quantities come from formulas and are only checked to be positive (`engine.rs:1349-1366`), so two merged lines near `Decimal::MAX` panic the request task. This needs absurd quantities (around 10^28). `checked_add`, raising an `evaluation_error`, would make it robust.

Resolution: `add_quantities` uses `checked_add`. A merged sum that does not fit is reported as an `evaluation_error` on the rule, which blocks quoting. Test: `merging_huge_quantities_is_an_error_not_a_panic`.

### Huge BOM quantities can panic the explosion

- Level: informational · Reliability
- Location: `crates/engineering/src/explode.rs:79`
- Status: fixed (d5a6225)

`gross` and `walk` multiply with unchecked `Decimal` operators (`crates/engineering/src/explode.rs:40-42`, `:79`), and `leaf_requirements` adds with `+=`. Line quantities are capped by `numeric(18,4)` (`migrations/20261105000006_engineering.sql:28`). The requested `quantity` query parameter is only checked to be positive (`crates/engineering/src/bom.rs:624-629`), and each BOM level multiplies again. A large request quantity, or a deep BOM with large line quantities, overflows and panics the handler task. Validating an upper bound on `quantity` and using checked operations would turn that into a 422.

Resolution: `explode` and `leaf_requirements` use checked multiplication and addition and return `ExplodeError::TooLarge`, which the endpoint answers with a 422. A checked computation covers both the request quantity and deep BOMs, so no separate upper bound was added. Tests: `huge_quantities_are_an_error_not_a_panic` and a `Decimal::MAX` request in `explodes_multi_level_bom_with_scrap`.

### Withdrawn models still get new orders

- Level: remediation_recommended · Correctness
- Location: `crates/configurator/src/routes.rs:962-965`
- Status: dismissed (benign race; same outcome as saving just before the change)

`create_configuration` checks the active revision and `models.active` (`crates/configurator/src/routes.rs:944-960`), evaluates, and inserts in a later transaction (`:964-990`). A withdrawal or a new activation committing in that window leaves a configuration on the revision it was evaluated with. That state is exactly what a save a moment earlier produces, and the design allows it: saved configurations stay on their revision (`routes.rs:338-339`), and a withdrawn model keeps its configurations (`routes.rs:952`). The saved result is consistent with its revision, so nothing is corrupted.

### Serials can link to another tenant's customer

- Level: remediation_recommended · Security
- Location: `crates/engineering/src/serials.rs:386-394`
- Status: dismissed (customers are shared master data across companies)

There is no tenant boundary on customers: `crm.customers` has no `company_id` by design (`docs/adr/0003-multi-company.md:12`, `migrations/20261105000002_crm.sql:5-9`). The CRM's own `get_customer` returns any customer for any company, joining only that company's terms (`crates/crm/src/lib.rs:205-228`). Storing a customer id on a serial unit and showing its name therefore exposes nothing a user of another company could not already read through the CRM.

### A failed condition leaves the field enabled

- Level: remediation_recommended · Correctness
- Location: `crates/configurator/src/engine.rs:825-829`
- Status: dismissed (the failure is an Error issue, which blocks quoting)

`condition` does fail open (`crates/configurator/src/engine.rs:823-831`), but the failed evaluation is always recorded as a `Severity::Error` `evaluation_error` (`engine.rs:612-617`). Every evaluation used downstream goes through `evaluate_row`, and `quote_configuration` refuses any result with errors (`crates/configurator/src/routes.rs:1129-1140`). No other crate consumes configurator results (only `apps/api/src/lib.rs:173`, `:425`, `:556` reference the crate). Showing the field while the error is displayed is the more useful behaviour for the author, and raw input cannot reach a quotation.

### Failed commit leaves orphaned uploaded media

- Level: informational · Reliability
- Location: `crates/products/src/media.rs:279`
- Status: dismissed (the worker's orphan sweep removes it)

If `tx.commit()` fails, no `core.files` row references the staged blob. The worker runs `BlobStore::sweep_orphans` periodically and removes unreferenced blobs older than 24 hours (`crates/core/src/blob_store.rs:216-219`, `apps/worker/src/main.rs:345-353`). The pending-reference lock taken while recording the file is released with the failed transaction, so the sweep is not blocked.

### One-way relations blocked in both directions

- Level: informational · Correctness
- Location: `crates/products/src/relations.rs:649-652`
- Status: dismissed (documented design)

ADR 0027 states that the API refuses the mirrored duplicate with 409, whatever `bidirectional` says (`docs/adr/0027-product-relations.md:19-20`). Treating the swapped sides as the same rule is intended, and the code comment at `crates/products/src/relations.rs:634` says so. Allowing separate reverse rules would be a feature change, not a bug fix.

### Bulk price change values can overflow

- Level: remediation_recommended · Reliability
- Location: `crates/products/src/bulk.rs:114-116`
- Status: fixed (f2c9f15)

Found while fixing sales-finance-pricing. The bulk price change `value` was not bounded (`crates/products/src/bulk.rs`, `compute`), and `change_price` (`crates/pricing/src/lib.rs:335-346`) multiplies and adds with unchecked `Decimal` operators. A huge percentage such as `1e27` panicked the request. A change that took a price below zero or past `numeric(18,4)` was previewed and then failed at insert with a server error.

Resolution: like the rounding-step check, `compute` now refuses a percentage of -100 or less or above 10,000, and an amount of 10^14 or more either way, with a 422. It also refuses, with a 422 that names the product and zone, a change that would give any product a negative price or one that does not fit `numeric(18,4)`. Test: the out-of-range cases added to `bulk_price_change_is_previewed_then_applied`.
