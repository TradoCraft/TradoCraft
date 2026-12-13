# Qodo review: crates/imports, crates/reports

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `crates/imports`, `crates/reports`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Former owners retain schedule control

- Level: action_required · Security
- Location: `crates/reports/src/schedule_routes.rs:618-619`
- Status: fixed (6ac38cc)

`update_schedule`, `delete_schedule` and `send_schedule` read the schedule with a plain `SELECT` (`load`, `crates/reports/src/schedule_routes.rs:161-171`) and check the owner against that unlocked copy (`:471-475`, `:581-586`, `:618-623`). The later `UPDATE`/`DELETE` only filter on id and company (`:506`, `:530`, `:587`), and `send_schedule` locks the row with `FOR UPDATE` (`:625`) but does not compare its `owner_id` with the caller again. If an admin takes the schedule over (`:528-529`) while a request from the former owner is between the check and the write, that request still goes through: its update makes the schedule the former owner's again, its delete removes it, or its send queues the mail built with the admin's permissions (`crates/reports/src/schedule.rs:456-464`). The race is real but the severity is overstated: the window is milliseconds, the former owner had these rights just before, the update path revalidates with the former owner's own permissions (`prepare`, `:527`), and a send goes to the recipients the admin just validated. Locking the row in `load` (or rechecking the owner on the locked row) closes it.

Resolution: update, delete and send load the schedule with `load_locked` (`FOR UPDATE`) and check the owner on that row, so a request from a former owner that waited behind an admin's takeover gets 403. Test: `a_former_owner_loses_a_schedule_an_admin_takes_over_meanwhile`.

### Shared reports expose restricted filters

- Level: remediation_recommended · Security
- Location: `crates/reports/src/routes.rs:329-332`
- Status: fixed (5a8d5e8)

`list_reports` and `get_report` only require `ReportsRead` and return the full stored definition of any own or shared report (`crates/reports/src/routes.rs:320-333`, `:381-388`, `to_report` at `:142-158`). The object and field permissions of the plan are only checked when the report is run (`require_plan`, `:196-201`, used at `:505-513`). So a reader without `InventoryCost` sees the field name and comparison value of a filter on `product.standard_cost` (`crates/reports/src/catalog.rs:159-162`, permission collected at `crates/reports/src/definition.rs:513-525`), and a reader without the sales permission sees saved filter values such as a customer name. What leaks is the saved filter, not record data, so impact is low; the definition could be redacted or the report hidden when `plan.permissions()` are not all held.

Resolution: `list_reports` leaves out, and `get_report` returns 404 for, a report of another user whose plan needs permissions the caller lacks; ADR 0042 describes it. Hiding was chosen over redacting the definition, since a redacted definition could not be run or copied anyway. Test: `shared_reports_the_caller_may_not_run_are_hidden`.

### Schedule lists expose private report names

- Level: remediation_recommended · Security
- Location: `crates/reports/src/schedule_routes.rs:398-400`
- Status: fixed (6ac38cc)

`list_schedules` returns every schedule of the company to anyone with `ReportsSchedule` (`crates/reports/src/schedule_routes.rs:394-405`), and the shared `SELECT` joins `reports.reports` to fill `report_name` without any visibility condition (`:122-129`). A private report may be scheduled by its owner (`prepare` accepts own or shared reports, `:282-290`), and a report can also be unshared after a colleague scheduled it, so its title is shown to colleagues for whom `/custom-reports` hides it (`crates/reports/src/routes.rs:179-186`). Only the name leaks; low impact.

Resolution: the schedule queries name the report only when it is shared or the caller's own; otherwise `report_name` is null, as documented on the field (OpenAPI and Dart client regenerated). Test: `schedules_do_not_name_private_reports_of_others`.

### One failed report can stall delivery

- Level: remediation_recommended · Reliability
- Location: `crates/reports/src/schedule.rs:581`
- Status: fixed (6ac38cc)

`run_due` picks the oldest due schedule across all companies (`crates/reports/src/schedule.rs:566-572`) and, on any error other than validation, not-found or forbidden, returns from the whole pass; the transaction rolls back, so `next_run_at` is not moved (`:574-581`). The next worker pass (`apps/worker/src/main.rs:323-327`) picks the same row first again. Most schedule-specific failures are already turned into validation errors and therefore recorded and skipped: bad time zone (`:84-95`), stored definition or helpdesk spec (`:372-373`, `:399-403`), row limits (`:381-386`), PDF rendering (`:322-332`). What is left is database or blob-store errors, which are usually global rather than tied to one schedule; a persistent one tied to a single report (for example a query hitting a statement timeout) would still block all later schedules. Likelihood is low; recording the failure and advancing, or skipping past the row within the pass, would remove the risk.

Resolution: an unexpected error (database, blob store) in one schedule rolls back, re-claims the row with `SKIP LOCKED`, records a generic `UNEXPECTED_ERROR`, moves the schedule to its next time and continues the pass; if recording fails too, the cause is global and the pass ends. ADR 0065 "Failures" is updated for this change. Test: `one_schedule_failing_unexpectedly_does_not_stall_the_others` (a trigger refuses one outbox address).

### Reports add unlike currencies together

- Level: remediation_recommended · Correctness
- Location: `crates/reports/src/catalog.rs:124-126`
- Status: fixed (5a8d5e8)

Quotation and order `subtotal`, `vat_total` and `total` are plain number fields (`crates/reports/src/catalog.rs:121-126`, `:142-146`) with no `unit_sql`. The guard that refuses a sum or average over mixed units exists (`crates/reports/src/definition.rs:457-460`, used for stock quantities at `catalog.rs:165-169`) but is not applied to the currency, so a sum or average over quotations in EUR and USD gives one meaningless figure, and the grand totals row (`crates/reports/src/engine.rs:158-168`) mixes currencies even when grouped by currency. Setting `unit_sql` to the currency column on the amount fields would reuse the existing guard. Note also that the guard is skipped in the deduplicated (joined) path (`definition.rs:462-477`), so stock quantities in different units are summed together when the report has joins.

Resolution: quotation and order subtotal, VAT and total carry the currency as their unit, and the unit check now also applies in joined (deduplicated) reports. A sum, average, minimum or maximum over several currencies comes back empty, in the rows and in the totals line; ADR 0042 is updated. Test: `summaries_do_not_add_up_different_currencies`.

### Charts show negative amounts as zero

- Level: remediation_recommended · Correctness
- Location: `crates/reports/src/pdf.rs:221`
- Status: fixed (5a8d5e8)

`pdf::chart` clamps each value with `.max(0.0)` for both the bar length and the pie total (`crates/reports/src/pdf.rs:217-250`), while the label keeps the signed value. For bars this is mostly a rendering limit: a negative group gets an empty bar next to its correct number. For a pie with mixed signs the shares are computed over the positive groups only, so the percentages shown do not match the totals. The existing test only covers the all-zero/negative case (`:530-536`). Severity is closer to informational; leaving the shares out when any value is negative would be enough.

Resolution: a pie chart shows no shares when any value is negative, instead of drawing it as zero. Unit test `a_pie_with_a_negative_value_shows_no_shares`.

### Report rows can disagree with totals

- Level: remediation_recommended · Correctness
- Location: `crates/reports/src/engine.rs:273-277`
- Status: fixed in part (5a8d5e8)

`engine::run` runs the page, the count and the totals as three separate statements (`crates/reports/src/engine.rs:260-295`). From the run and export routes they go over a plain pool connection (`crates/reports/src/routes.rs:505-513`), and in the scheduled path they share a transaction but at the default READ COMMITTED level, so each statement sees its own snapshot. A change between the statements can make the rows, `total` and grand totals of one response disagree. This is a transient, cosmetic inconsistency; severity closer to informational. Running the three statements in a REPEATABLE READ read-only transaction would fix it.

Resolution: run, run-definition and export use a new `engine::snapshot` (REPEATABLE READ, READ ONLY), so rows, count and totals come from one snapshot. The scheduled worker keeps READ COMMITTED: it shares the transaction that claims the row with `FOR UPDATE SKIP LOCKED` and queues the mail, where REPEATABLE READ would raise serialization errors. No test: there is no deterministic way to commit between two statements of one run.

### Exports skip entity read permissions

- Level: action_required · Security
- Location: `crates/imports/src/routes.rs:394-397`
- Status: dismissed (read permission is enforced inside `entity.export`)

`export_entity` calls `ImportEntity::export` (`crates/core/src/import/entity.rs:130-133`), which calls `export_erased`, i.e. `engine::export_rows::<E>` (`entity.rs:45-50`). That function starts with `user.require(E::READ)?` (`crates/core/src/import/engine.rs:675-681`) before calling the entity's own export. An import admin without the entity's read permission gets a 403. The check is in `crates/core`, outside the submitted scope.

### Queued work has no worker caller

- Level: action_required · Reliability
- Location: `crates/reports/src/schedule.rs:560`
- Status: dismissed (both passes are called by the worker in the full tree)

The worker runs `tradocraft_imports::run_pending` in its own looping task (`apps/worker/src/main.rs:211-216`) and `tradocraft_reports::schedule::run_due` in the main loop (`apps/worker/src/main.rs:323`). Both are also covered by integration tests (`apps/api/tests/imports_worker.rs`, `apps/api/tests/report_schedules.rs`). `apps/worker` was outside the submitted scope.
