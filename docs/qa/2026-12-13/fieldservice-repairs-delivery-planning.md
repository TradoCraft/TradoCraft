# Qodo review: crates/fieldservice, crates/repairs, crates/delivery, crates/planning

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `crates/fieldservice`, `crates/repairs`, `crates/delivery`, `crates/planning`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Technicians can be double-booked

- Level: action_required · Correctness
- Location: `crates/planning/src/lib.rs:506-508`
- Status: fixed (aaa1687)

`schedule_job` locks only the job row (`FOR UPDATE OF j`, `crates/planning/src/lib.rs:506-508`), then reads the technicians' booked jobs (`crates/planning/src/lib.rs:167-183`) and runs `detect` before writing. Nothing serialises two schedules for the same technician: there is no lock on the technician, no advisory lock, and no exclusion constraint on `field.job_technicians`/`field.jobs` in the migrations. Two planners scheduling different jobs onto the same technician and time at once both see the slot free and both commit, without `force`. The window is small (two requests in the same moment), so the level is arguably remediation_recommended, but the double-booking check is the core promise of ADR 0024.

Resolution: Placing a job now takes a transaction-scoped advisory lock per technician (`planning.technician:<id>`, in id order) in `booking_conflicts` before the calendars are read, after the job row lock. A second planner booking the same technician waits and then sees the first job (409 unless forced). Test: `a_second_planner_booking_the_same_technician_waits_and_sees_the_first_job` (planning.rs).

### Reports reuse another payer's signature

- Level: action_required · Security
- Location: `crates/fieldservice/src/lib.rs:784-787`
- Status: fixed (ef07904)

`update_job` (`crates/fieldservice/src/lib.rs:772-800`) has no status check at all, so a planner can change `customer_id` and `contact_id` on a completed job whose customer has already signed. `field.job_signatures` is left as it is, and `render` (`crates/fieldservice/src/report.rs:281-308`) draws the stored signature next to the new customer; `send_report` (`crates/fieldservice/src/report.rs:414-460`) has no check on `report_sent_at`, so a resend mails that PDF to the new customer's address. The signer name and signature image of one customer can thus reach another. It needs a planner (`FieldPlan`) to make the edit, so this is a data-integrity gap with a disclosure side effect rather than an attack by an outsider; remediation_recommended would fit better.

Resolution: `update_job` locks the job and refuses a customer change (409) once the job has a signature row (signed or declined) or its report was sent; contacts must still belong to the customer. Reopening now also drops the signature (see "Reopened jobs keep old sign-offs"). Test: `the_customer_of_a_signed_job_cannot_change`.

### Job edits skip booking checks

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/lib.rs:787-789`
- Status: fixed (ef07904)

`create_job` and `update_job` write `scheduled_start`/`scheduled_end` and replace the technicians directly (`crates/fieldservice/src/lib.rs:730-750`, `781-798`), with only a company-membership check on the technician IDs (`crates/fieldservice/src/lib.rs:661-666`). The conflict detection of the planning board (`crates/planning/src/lib.rs:536-585`) is not run, so the job form still allows the "blind" double booking that ADR 0024 (context, `docs/adr/0024-planning-board.md:5-7`) set out to stop. Either run the same check (with a force flag) or document that the form is an override.

Resolution: The job form now runs the board's checks via `tradocraft_planning::booking_conflicts` (same technician lock) when an open job gets or changes an appointment with technicians: double bookings and absences are a 409 unless `?force=true`; warnings stay on the board. Edits that keep appointment and technicians are not checked, so a forced job stays editable. To make this possible the dependency was inverted (fieldservice now depends on planning). The Flutter job form asks for confirmation on that 409 and retries with `force`; the web-ui form only shows the 409 message. Tests: `the_job_form_checks_bookings_like_the_board`; `field.rs` helper now forces its repeated appointment.

### Assigned jobs can vanish from the board

- Level: remediation_recommended · Correctness
- Location: `crates/planning/src/lib.rs:522-524`
- Status: fixed (aaa1687)

`schedule_job` accepts any active member of the company (`calendar::ensure_member`, `crates/planning/src/calendar.rs:149-169`), and `prepare` in fieldservice does the same for the job form. The board, however, builds lanes only for users with the `technician` role (`crates/planning/src/lib.rs:89-97`), and the backlog excludes any scheduled job that has an assignee (`crates/planning/src/lib.rs:417-421`). A scheduled job assigned only to a non-technician (or to someone whose technician role was later removed) is in neither the lanes nor the backlog.

Resolution: Instead of restricting assignment (the job form, contract templates and role changes would still produce such jobs), the board appends a lane for every other user assigned to a job of the period, after the technicians. ADR 0024 updated. Test: `a_job_assigned_to_a_colleague_without_the_technician_role_has_a_lane`.

### Suggestions hide valid overnight slots

- Level: remediation_recommended · Correctness
- Location: `crates/planning/src/suggest.rs:65-68`
- Status: fixed (aaa1687)

`gaps_on` pads every booking by the travel buffer (`crates/planning/src/suggest.rs:63-68`), while `detect` applies the buffer only between jobs that share a calendar day (`buffer_between`, `crates/planning/src/conflicts.rs:155-169`). A booking ending shortly before midnight therefore blocks the first minutes of the next day in suggestions, though scheduling there raises no conflict. It only matters where working hours start right after midnight, so the impact is small (informational would be fair).

Resolution: `gaps_on` pads a booking with the travel buffer only when the booking touches the day being searched, the same rule as `buffer_between`. Unit test: `a_job_of_the_evening_before_keeps_no_buffer_into_the_next_day`.

### Clock changes break suggested times

- Level: remediation_recommended · Correctness
- Location: `crates/planning/src/lib.rs:726-727`
- Status: fixed (aaa1687)

`suggestions` converts the local start and end of each slot to UTC separately with `timestamp AT TIME ZONE` (`utc_of`, `crates/planning/src/lib.rs:699-708`, used at `726-727`). For a local time in the skipped hour of a spring-forward night PostgreSQL resolves it one hour later, so a short slot starting in that hour can come back with start after end, which `schedule_job` rejects (`crates/planning/src/lib.rs:497-501`); longer slots come back an hour short. Requires working hours covering the switch hour (Sunday night), so real but rare.

Resolution: `suggestions` converts only the slot start to UTC and adds the slot length, so slots keep their duration and always end after they start. Test: `suggestions_keep_their_length_on_the_night_the_clocks_change` (Sunday 28 March 2027, Europe/Brussels; the slot can be scheduled as returned).

### Contract edits miss in-flight visits

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/contracts.rs:1055-1057`
- Status: fixed (71e5b14)

`generate_due_visits` reads all active templates with their contract dates before any lock (`crates/fieldservice/src/contracts.rs:989-1000`) and `generate_one` only rechecks the contract status under `FOR SHARE` (`crates/fieldservice/src/contracts.rs:1043-1057`). An edit committed in between (`update_contract`, `crates/fieldservice/src/contracts.rs:666-699`, `save_children` at `517-568`) can leave the worker creating a visit from an outdated template, from a disabled one, or past a shortened end date. If the template was deleted, the `contract_visits.template_id` foreign key (`migrations/20261111000001_field_service_completion.sql:90`) fails the insert, and the `?` aborts the whole worker pass for that tick (`apps/worker/src/main.rs:303`). Re-reading the template and contract dates after the lock would close it.

Resolution: `generate_one` now takes the template id and `today`, and after `FOR SHARE` on the contract (contract edits lock it `FOR UPDATE`) re-reads the template and the contract's start/end dates; a missing or disabled template, or a date no longer due under the saved recurrence, lead days and dates, generates nothing instead of failing. A deleted template no longer aborts the worker pass. Tests: `a_template_deleted_while_the_worker_runs_generates_nothing`, `a_template_disabled_or_moved_while_the_worker_runs_is_respected`.

### Disabled renewals can still extend terms

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/contracts.rs:968-969`
- Status: fixed (71e5b14)

Candidates are selected with `auto_renew` (`crates/fieldservice/src/contracts.rs:954-957`), but the renewing `UPDATE` only guards on `status = 'active' AND end_date = $3` (`crates/fieldservice/src/contracts.rs:968-969`). A planner who switches off renewal (without changing the end date) between the scan and the update still gets the contract extended and a `renewed` audit entry. Adding `AND auto_renew` to the update is enough. Narrow window, low impact.

Resolution: The renewing `UPDATE` now also requires `auto_renew`. Test: `switching_off_renewal_while_the_worker_runs_stops_it`.

### Reopened jobs keep old sign-offs

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/lib.rs:1010-1013`
- Status: fixed (ef07904)

`reopen_job` clears only `completed_at` (`crates/fieldservice/src/lib.rs:1010-1013`); the signature and `report_sent_at` stay. `ensure_signable` then refuses a new signature because the report was sent (`crates/fieldservice/src/extras.rs:431-435`), while `send_report` has no such guard (`crates/fieldservice/src/report.rs:414-429`). After further work and a new completion, the next report goes out with the customer's earlier sign-off, which does not cover the added work.

Resolution: `reopen_job` now deletes the signature row and its file and clears `report_sent_at`/`report_sent_to`; the audit event `reopened` records that a signature was removed and the earlier send time, and the earlier `signed`/`report_sent` events remain. ADR 0020 updated. Test: `reopening_a_job_drops_its_sign_off`.

### Sent signatures can change mid-send

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/extras.rs:423-425`
- Status: fixed (ef07904)

`ensure_signable` reads `report_sent_at` through `load_job`, which takes no row lock (`crates/fieldservice/src/lib.rs:310-325`), and `send_report` reads the status and renders without locking the job either (`crates/fieldservice/src/report.rs:414-460`). A signature upload that passes its check just before a send commits can commit just after it, so the stored signature differs from the one in the mailed PDF. `FOR UPDATE` on the job in both paths would serialise them.

Resolution: New `lock_job` (`FOR UPDATE` on the job row) is taken first by `ensure_signable` (sign and decline) and `send_report`, so a signature either goes into the report or is refused after it. Test: `a_signature_waits_for_a_report_being_sent`.

### Signature retries can rename signers

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/extras.rs:499-502`
- Status: fixed (ef07904)

On a replay (`created == false`, same file, same size; `crates/fieldservice/src/extras.rs:480-494`) `sign_job` still runs the upsert, which overwrites `signer_name` and `captured_by` while keeping `signed_at` (`crates/fieldservice/src/extras.rs:499-504`), and skips the audit entry (`crates/fieldservice/src/extras.rs:520-532`). A retry with another name silently re-attributes the signature. Returning early on a replay (or rejecting a different name) fixes it. Low impact.

Resolution: A replay (same client id, same file) now returns the job unchanged without the upsert; a replay with another signer name is a 409. Test: `a_replayed_signature_with_another_signer_is_a_conflict`.

### Concurrent completions overwrite notes

- Level: remediation_recommended · Correctness
- Location: `crates/fieldservice/src/lib.rs:946-948`
- Status: fixed (ef07904)

`complete_job` reads the job without a lock (`load_job`, `crates/fieldservice/src/lib.rs:310-325`, called at `935`), checks `ensure_open`, and then updates by ID only (`crates/fieldservice/src/lib.rs:942-947`). Two technicians completing the same open job at once both pass, and the second overwrites the first one's notes instead of getting the documented 409. Adding `AND status NOT IN ('completed','cancelled')` to the update (and checking the row count) or locking the row closes it.

Resolution: `complete_job` (and start, cancel, reopen, update) lock the job row before reading it; the second completion waits, then is a replay (same notes) or a 409. Test: `a_completion_waiting_for_another_one_is_a_conflict`.

### Repairs can be linked to another customer's unit

- Level: remediation_recommended · Correctness
- Location: `crates/repairs/src/warranty.rs:609-615`
- Status: fixed (fffd85f)

The automatic lookup only considers units of the repair's customer or without a customer (`find_candidates`, `crates/repairs/src/warranty.rs:133-139`), but an explicit `set_serial_unit` checks company and product only (`load_unit`, `crates/repairs/src/warranty.rs:147-160`; check at `609-615`). A unit registered to a different customer of the same company can be linked, and the warranty is then decided on that unit's date. This is staff-only (`RepairsIntake`) and within one company, so it is an integrity issue rather than a disclosure. The `add_part` half of the finding is weaker: a part's serial unit is normally stock without a customer.

Resolution: `set_serial_unit` refuses a unit registered to another customer (422), matching `find_candidates`; units without a customer stay linkable. `add_part` left as is (stock units normally have no customer). Test: `a_unit_of_another_customer_cannot_be_linked`.

### Warranty can change on shipped repairs

- Level: remediation_recommended · Correctness
- Location: `crates/repairs/src/warranty.rs:362-366`
- Status: fixed (fffd85f)

`void_warranty` and the override removal refuse `shipped` and `cancelled` repairs (`crates/repairs/src/warranty.rs:397`, `475`), but `recheck_warranty` (`crates/repairs/src/warranty.rs:355-367`) and `set_serial_unit` (`crates/repairs/src/warranty.rs:592-640`) have no status check, and `refresh` writes `warranty` and `warranty_auto` unconditionally (`crates/repairs/src/warranty.rs:218-229`). A closed repair's warranty outcome can thus still change after it was invoiced or shipped. Note `set_serial_unit` also requires `RepairsIntake`, not only `RepairsRoute` as Qodo says.

Resolution: Recheck and `set_serial_unit` are a 409 on shipped/cancelled repairs (shared `ensure_warranty_open`), a manual warranty change in `update_repair` too, and `refresh` leaves closed repairs untouched (so editing a closed repair does not rerun the lookup). Test: `the_warranty_of_a_closed_repair_no_longer_changes`.

### Photo retries duplicate repair events

- Level: informational · Correctness
- Location: `crates/repairs/src/lib.rs:991-992`
- Status: fixed (fffd85f)

`attach_photo` returns `Ok(())` for a replayed upload (same file already linked; `crates/repairs/src/lib.rs:923-937`), but `upload_photo` (`crates/repairs/src/lib.rs:982-1005`) and the portal's `add_photo` (`crates/repairs/src/portal.rs:237-252`) add a `photo` event regardless. Each retry adds a timeline entry, with the retry's caption rather than the stored one. Cosmetic.

Resolution: `attach_photo` returns whether it attached a new photo; staff upload and portal add the `photo` event only then. Test: extended `photos_are_checked_stored_served_and_retries_are_harmless`.

### The four new crates cannot build

- Level: action_required · Reliability
- Location: `crates/delivery/Cargo.toml:4-7`
- Status: dismissed (partial-tree artifact: workspace manifest exists)

The root `Cargo.toml` defines the workspace and lists all four crates as workspace dependencies (`Cargo.toml:23-30`), so the inherited package metadata and dependencies resolve. Qodo saw only the four crate folders.

### Active contracts generate no visits

- Level: action_required · Reliability
- Location: `crates/fieldservice/src/contracts.rs:952`
- Status: dismissed (partial-tree artifact: the worker calls it)

The worker calls `generate_due_visits` on every tick (`apps/worker/src/main.rs:303`), and it is covered by integration tests (`apps/api/tests/field_service.rs:885-1076`). Qodo did not see `apps/`.

### Customers cannot use the repair portal

- Level: remediation_recommended · Correctness
- Location: `crates/repairs/src/lib.rs:1045-1047`
- Status: dismissed (partial-tree artifact: portal routes live in crates/portal)

`crates/portal` imports `tradocraft_repairs::portal` (`crates/portal/src/lib.rs:32`) and exposes list, announce, read and photo routes under `/portal/repairs` (`crates/portal/src/lib.rs:527-622`, registered at `923`). The staff routers of all four crates are merged in `apps/api/src/lib.rs:165-171`.

### Intake links parcels to closed repairs

- Level: remediation_recommended · Correctness
- Location: `crates/repairs/src/packages/mod.rs:1026`
- Status: dismissed (by design: ADR 0030 lets one repair arrive in several parcels)

ADR 0030 states that one repair can arrive in several parcels, for example product and accessories sent separately, and that no constraint limits this (`docs/adr/0030-incoming-packages-and-repair-handover.md:155-157`). Rejecting only `cancelled` and `shipped` (`crates/repairs/src/packages/mod.rs:1026-1030`) matches that; a repair in work keeps its status, and only `announced` moves to `received`. The doc comment on `PackageRepairLinkInput.repair_id` ("announced (or already received)", `crates/repairs/src/packages/mod.rs:949`) is narrower than the behaviour and could be reworded.

### Repairs can attach another company's product

- Level: action_required · Security
- Location: `crates/repairs/src/lib.rs:471-476`
- Status: dismissed (products are shared master data without company_id)

`products.products` has no `company_id` column (`migrations/20261105000003_products_pricing.sql:5-11`); products are shared across companies by design (ADR 0003, and `docs/adr/0027-product-relations.md:44`). There is no "other company's product", so the existence check at `crates/repairs/src/lib.rs:471-476` is the correct check.

### Packages can reference another company's customer

- Level: action_required · Security
- Location: `crates/repairs/src/packages/mod.rs:250-254`
- Status: dismissed (customers are shared master data without company_id)

`crm.customers` has no `company_id` (`migrations/20261105000002_crm.sql:5`); customers and contacts are shared across companies (ADR 0003, `docs/adr/0058-vat-number-validation-and-lookup.md:50`, `docs/adr/0014-contacts-calls-and-customer-portal.md:12`). `ensure_customer` (`crates/repairs/src/packages/mod.rs:250-261`) and the unscoped joins on `crm.customers` are therefore correct; the packages and repairs themselves are filtered on `company_id`.
