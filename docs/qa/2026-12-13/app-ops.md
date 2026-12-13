# Qodo review: app/lib/features (operations)

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `app/lib/features/inventory`, `purchasing`, `production`, `mrp`, `delivery`, `packages`, `repairs`, `field` (including `field/offline`), `planning`
- Mode: `--full --deep`
- Reviewed as a partial tree: Qodo did not see `app/lib/app`, `app/lib/shared`, `app/lib/framework`, the generated client in `app/lib/api` or the server. Each finding below was checked against the full tree at the reviewed commit, including the recent offline queue, company pinning and sign-in commits (a27af6d5, d61299a4, c57ed073, 1c66ab63, 3d1944ab, 948d8e83, a8691ce4, 8b2b66ef).

## Findings

### Users share offline jobs and writes

- Level: action_required · Security
- Location: `app/lib/features/field/offline/kv_store.dart:96-100`
- Status: fixed (a83bb8d)

The per-user storage key is `serverUrl|dev:<email>` for dev sign-ins, but only `serverUrl|token:<companyId>` for token sign-ins (`kv_store.dart:95-101`). The access token is left out on purpose because it changes, and nothing else identifies the account. Two technicians who sign in with tokens for the same company on one device therefore share the offline queue (`offline_queue.dart:544-551`) and the job cache (`job_cache.dart:93-95`). Signing out clears neither (`app/lib/app/session.dart:104-109`). The second technician sees the first one's cached jobs when offline (`jobs_page.dart:85`), and can discard them or replay them under their own token. The legacy unpinned store (`kv_store.dart:108-112`) is adopted with no owner check either (`offline_queue.dart:218-245`). ADR 0022 says "two people on one device do not send each other's work" (`docs/adr/0022-technician-offline-queue.md:41`), and that promise only holds for dev users and across companies. The leak stays inside one company, so the impact is limited to staff of that company, but the gap is real. Fix: add the user id from `/me` to the token scope.

Resolution: The per-user storage of a token sign-in is now keyed by server, company and the token's `sub` claim (`kv_store.dart`, `userKvStoreProvider`), the same subject the tutorial scope already used; `tokenSubject` moved to `app/session.dart`. A token without a readable subject gets in-memory storage only, so nothing is kept on the device under a shared name. The pre-pinning store a pinned sign-in adopts is `token::<sub>`, so adoption only takes the same person's writes; the old unowned `token:` store is no longer read (no live installs). Sign-out still leaves the queue under the user's own prefix, as ADR 0022 says; the ADR now names the subject in the key. Test: `two token sign-ins of one company keep separate storage`.

### Technicians get the wrong work hours

- Level: action_required · Correctness
- Location: `app/lib/features/planning/hours_tab.dart:35-39`
- Status: fixed (403a207)

`_load` reads `_user` when the request starts, but applies whatever response arrives last to `_blocks`, with no token or scope check (`hours_tab.dart:32-48`). The dropdown calls `_load` on every change (`hours_tab.dart:106-110`). `_save` sends the current `_user` with the blocks on screen (`hours_tab.dart:64-84`). If the planner switches from technician A to technician B and A's response comes in last, A's hours appear under B. Pressing Save then writes them to B. This is a narrow race, but the result is silently wrong data. The other loaders in the app already use the request-token pattern that would fix it (`mrp_page.dart:47`, `schedule_dialog.dart:87`).

Resolution: `HoursTab._load` takes a request token and drops any answer that is not the latest, so a late answer for technician A no longer lands under B (and is not saved there). Test: `a late answer for another technician does not replace the hours`.

### Offline changes vanish after restart

- Level: action_required · Reliability
- Location: `app/lib/features/field/offline/offline_queue.dart:312-315`
- Status: fixed (a83bb8d)

Inside `_listed`, the op record is saved, then the op is added to `_ops`, then the index is saved (`offline_queue.dart:311-316`). If the index write throws (`_Prefs.set` throws when `setString` returns false, `kv_store.dart:55-59`), the op stays in memory. A second save with the same id then returns it as already queued (`offline_queue.dart:285-286`). `_load` only finds ops through the index (`offline_queue.dart:191-198`), so if the app restarts before anything else rewrites the index, the op is lost. Severity is overstated. A storage write has to fail first. The op is still sent while the app keeps running. Any later enqueue or removal rewrites the index from `_ops` (`offline_queue.dart:266-267`) and repairs it. remediation_recommended is a fairer level. The fix is simple: add to `_ops` only after `_saveIndex` succeeds, or roll back on error.

Resolution: Level confirmed as remediation_recommended. `enqueue` removes the op from `_ops` again (and its stored record and file) when the index write fails, and rethrows, so the caller reports the failure instead of showing a change that would be gone after a restart. Test: `a change whose list cannot be saved is reported, not kept`.

### Offline writes can outlive the session

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/field/offline/offline_queue.dart:314-318`
- Status: fixed (a83bb8d)

`process()` stops after a request if `_disposed` is set, so a replaced queue does not touch the shared list (`offline_queue.dart:362-364`, test `a replaced queue does not touch the shared list when its request ends`). `enqueue` has no such check. `submitWrite` holds on to the queue it started with and calls `enqueue` after a network failure (`offline_queue.dart:585-590`). The queue is rebuilt whenever `dioProvider` changes, which happens on any session change, including a new token on the same store (`app/lib/app/api.dart:13-14`). A late `enqueue` on the old queue then writes the index from its stale `_ops` (`offline_queue.dart:266-267`). That can drop an op the new queue listed in the meantime. The new queue's next index write then drops the old queue's op in turn. After that, `notifyListeners` is called on a disposed notifier, which fails a debug assertion. For the pinning handoff, d61299a4 moves anything still listed in the unpinned store on the next run. When the store stays the same, nothing repairs the index.

Resolution: A replaced (disposed) queue no longer writes its stale `_ops`: a late `enqueue` stores the op and appends its id to the stored index inside the shared `_listed` chain, and does not notify. Every live list change (`enqueue`, `_remove`, `_adopt`) and the start of `process()` first picks up ids listed on the device but unknown in memory (`_pickUp`), so neither queue drops the other's op. Test: `a write queued by a replaced queue is kept and sent by the new one`.

### Expired login freezes a job's offline writes

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/field/offline/offline_queue.dart:410-417`
- Status: fixed (a83bb8d)

`_classify` counts every 4xx except 408 and 429 as permanent. A failed op then blocks the job's later ops until the user retries or discards it (`offline_queue.dart:379-384`, `:342-345`). For 403, 404, 409 and 422 this is the documented design (ADR 0022 line 55). For 401 it is not. Nothing in the app handles 401 globally (`app/lib/app/api.dart:13-42` adds only the company-pin and tutorial interceptors). After a new sign-in, the op stays `failed` on disk and needs a manual retry for each job. The company-pin refusal comes back as a cancel with no response (`api.dart:229-234`), so it counts as a network error and is not affected. Treating 401 as transient, or pausing the queue until the next sign-in, would fix it.

Resolution: A 401 is its own result (`SendResult.signedOut`): the run stops like after a network error, the op keeps waiting (not failed, no per-op delay), and the queue built for the next sign-in sends it at once. ADR 0022 lists the 401 case. Test: `an expired sign-in pauses the run and fails nothing`.

### Offline job details escape eviction

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/field/offline/job_cache.dart:51-54`
- Status: fixed (a83bb8d)

`saveDetail` reads the index, edits it and writes it back with no serialisation (`job_cache.dart:45-58`). The prefetch loop in `jobs_page.dart:96-110` and the detail screen (`job_screen.dart:77`) can overlap, and the last write drops the other's id. The dropped record is never evicted. Each such race leaves one job's data behind for good, until that job is saved again. Low impact.

Resolution: `JobCache.saveDetail` runs its index read-modify-write in a chain per device storage (like the queue's `_listed`), so the prefetch and the job screen no longer drop each other's id. Test (in 46cee44): `job details saved at the same time all stay listed`.

### Offline jobs show conflicting status

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/field/jobs_page.dart:205-208`
- Status: fixed (46cee44)

The list shows `j.status` and the task counters straight from the server or cache (`jobs_page.dart:229-244`). `JobScreen` lays the queued changes over its view (`job_screen.dart:205-209`, `pending_overlay.dart:13-31`). While a start or task tick waits to sync, the list and the detail disagree. Only `PendingSyncBanner` hints at it (`jobs_page.dart:190`). This is a UX inconsistency with no data loss.

Resolution: The jobs list lays the queued changes over each job (`applyPendingToJob` in `pending_overlay.dart`: start, complete, added tasks, ticks and unticks) and adds "Waiting to sync" to jobs with queued changes, rebuilding when the queue changes. A tick counts as one more task done (the list has no task details), clamped to the total. Test: `the jobs list shows the changes waiting to sync`.

### Planners initially miss other jobs

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/field/jobs_page.dart:116-118`
- Status: fixed (46cee44)

`_jobs ??= _fetch(planner)` runs once (`jobs_page.dart:120`), with `planner` worked out from `meProvider` and an empty fallback. The shell shows its child while `/me` is still loading (`app/lib/app/shell.dart:224-234`), so a cold start or a restored tab on `/jobs` can fetch `listMyJobs` for a planner. When `/me` resolves, the page switches to planner controls and the "Jobs" title but keeps the technician list until a filter change or a pull to refresh. It also caches that list for offline use (`jobs_page.dart:81`).

Resolution: `JobsPage` fetches only once `/me` has answered or failed (a failure is the offline technician case, which has a local copy), and refetches when the planner view changes. Test: `a planner waits for /me and gets every job`.

### Contract edits repeat two requests

- Level: remediation_recommended · Performance
- Location: `app/lib/features/field/contract_screen.dart:484-485`
- Status: fixed (691c31c)

`future: _field.listContractUpcoming(...)` and `listContractJobs(...)` are created inside `build` (`contract_screen.dart:485`, `:516`). The `ValueKey('...-$_generation')` keeps the widget, but every `setState` (the auto-renew switch, the date pickers, the clear button at `:383-393`) starts two new requests. This wastes requests but shows nothing wrong.

Resolution: The upcoming visits and contract jobs futures are created once per contract id and `_generation` (`_loadLists`) and reused across rebuilds. No dedicated test; the field service tests pass.

### Delivery actions touch closed screens

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/delivery/delivery_screen.dart:218-222`
- Status: fixed (691c31c)

`_save`, `_ship` and `_cancel` call `_fill` after their request returns, with no `mounted` check (`delivery_screen.dart:222`, `:244`, `:266`). `_fill` sets `.text` on controllers that `dispose` may already have released (`:64-79`). `_run` catches the resulting error and stays quiet when unmounted (`:281-289`). However, `_run` also calls `setState(() => _busy = true)` with no `mounted` check (`:282`). If the user leaves during the closure check that `_ship` awaits after saving (`:226`, `:231`), the ship request is still sent from the closed screen. The practical effects are debug assertions and a shipment sent after the user left. Low impact.

Resolution: `_run` returns at once when unmounted, `_save`, `_ship` and `_cancel` check `mounted` before `_fill`, and `_ship` stops after the save (and its closure check) when the screen was left, so no shipment is sent from a closed screen.

### Proposal pagination gets stuck

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/mrp/mrp_page.dart:47-50`
- Status: fixed (691c31c)

`_loadFirst` bumps `_token` and resets `_items`, `_hasMore` and `_loading`, but not `_loadingMore` (`mrp_page.dart:46-53`). A `_loadMore` that is still running then returns early on the token check without clearing `_loadingMore` (`:88`, `:95`). Two things follow. The footer shows a spinner instead of "Load more" (`:359`), and `_loadMore` refuses to run (`:76`). This lasts until the page is rebuilt. Resetting `_loadingMore` in `_loadFirst` fixes it.

Resolution: `_loadFirst` resets `_loadingMore`. Test: `a next page overtaken by a filter change does not block more`.

### Clock changes shift scheduled jobs

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/planning/resource_board.dart:250-253`
- Status: fixed (403a207)

Day ends are computed as `day.add(const Duration(days: 1))` (`resource_board.dart:55`, `:345`, `agenda_view.dart:38`). That adds 24 hours, so on DST days the next local midnight comes out as 23:00 or 01:00. A drop builds its start as `day.add(Duration(minutes: minute))` (`resource_board.dart:253`), and positions come from `t.difference(day).inMinutes` (`:258`). Both treat elapsed minutes as clock minutes, so on a DST day a drop after the switch saves a start one hour off from the slot it was dropped on. `DateTime(y, m, d + 1)` and `DateTime(y, m, d, h, min)` would fix it. `_days` in `planning_page.dart:52-59` already builds days that way. This affects two days a year in DST zones.

Resolution: New helpers in `board_model.dart`: `nextDay` (calendar midnight) and `clockMinutes` (clock minutes after a day's midnight). The board segments, ghost, agenda and schedule dialog use `nextDay`; a drop builds `DateTime(y, m, d, 0, minute)`, and block positions use `clockMinutes`. Test: `days and board positions follow the clock, also when it changes` (meaningful when the test machine is in a DST zone).

### Weekly plans can lose six days

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/planning/planning_page.dart:143-144`
- Status: fixed (403a207)

`_onDrop`, `_plan` and `_open` reload with the `week` value captured when they started (`planning_page.dart:143`, `:153`, `:158`). If the planner switches from day to week while one is running (`:266-270`), the late reload fetches one day while the board draws seven columns. This is a narrow race. The fix is to read `_week` (and the phone check) at reload time.

Resolution: `_onDrop`, `_plan` and `_open` reload with `_weekNow`, read when the reload starts (the mode and the phone check), instead of the value captured at the start. No dedicated test.

### Rapid skill changes overwrite each other

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/planning/schedule_dialog.dart:106-109`
- Status: fixed (403a207)

`_toggleSkill` builds the full replacement set from `_required` and only stores it after `setJobSkills` returns (`schedule_dialog.dart:106-118`). The chips stay enabled in the meantime (`:224-228`). Two quick taps send two lists based on the same old set, and the second one wins. The `setState` after the await also has no `mounted` check (`:114`).

Resolution: The skill chips are disabled while a change is saved (`_savingSkills`), so the next change starts from the saved set; the `setState` after the await checks `mounted`.

### Overnight schedules cannot be edited

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/planning/schedule_dialog.dart:81-84`
- Status: fixed (403a207)

The dialog keeps one `_day` and two `TimeOfDay` values (`schedule_dialog.dart:58-66`), and `_at` rebuilds both ends on `_day` (`:81-82`). The board supports items that span days: segments are cut per day (`resource_board.dart:51-66`). For a visit that ends the next morning, `_valid` is false, so Save is disabled (`:84`). If the end time happens to be later than the start, the visit is saved as a same-day visit instead.

Resolution: The dialog keeps the number of days between start and end (`_endDays`, taken from the stored end or a suggestion). Picking an end at or before the start makes it the next morning (shown as "(+1)"); a visit of several days keeps its days. No widget test (the time picker is awkward to drive); check on a device.

### Saved dates can break date pickers

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/planning/schedule_dialog.dart:139-142`
- Status: fixed (403a207, 691c31c)

`_pickDay` passes the stored `_day` as `initialDate` with `firstDate: now - 30 days` (`schedule_dialog.dart:137-142`). `PoDateField` does the same with `firstDate: DateTime(now.year - 1)` (`po_form.dart:43-47`). `showDatePicker` asserts that `initialDate` lies in that range. A job planned more than 30 days ago, or a draft PO with an expected date before last year, fails that assert in debug builds and opens out of range in release. The schedule dialog case is the more likely one. A fix is to clamp `initialDate`, or widen `firstDate` to the stored value.

Resolution: The schedule dialog (403a207) and `PoDateField` (691c31c) widen `firstDate`/`lastDate` to include the stored date.

### Planning tabs get stuck loading

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/planning/planning_settings_page.dart:80-83`
- Status: fixed (403a207)

`SettingsTab.initState` calls `getPlanningSettings().then(...)` without `onError` (`planning_settings_page.dart:80-88`). `HoursTab._load` awaits with no try/catch (`hours_tab.dart:32-36`). On failure, `_loaded` stays false, so the tab shows a spinner forever, with no message and no retry (`planning_settings_page.dart:118`, `hours_tab.dart:117`).

Resolution: `SettingsTab` and `HoursTab` keep the load error and show it with Retry (`LoadFailed` in `hours_tab.dart`) instead of a spinner. Test: `settings that fail to load offer to try again`.

### Planning actions fail without feedback

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/planning/schedule_dialog.dart:127-130`
- Status: fixed (403a207)

`_loadSuggestions` (`schedule_dialog.dart:127-135`), the absence delete (`absences_tab.dart:100-106`) and the skill delete (`skills_tab.dart:138-145`) await API calls with no catch. The app has no global error handler that would show them (none in `app/lib/main.dart` or `app/lib/app`). A refusal or a dropped connection just leaves the screen as it was.

Resolution: Loading suggestions, deleting an absence and deleting a skill (including the reload after it) catch the error and show it in a snackbar.

### Buildable products disappear from search

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/production/production_page.dart:403-406`
- Status: fixed (691c31c)

The picker asks for 20 products of any type and then keeps only manufactured or configurable ones on the device (`production_page.dart:399-411`). The API accepts a `product_type` filter (`app/lib/api/generated/clients/products_client.dart:368`), but it takes a single value, so both types would need either two calls or server support for several. With a broad search, the first 20 hits can be all purchased items, and the picker comes up empty.

Resolution: The `product_type` filter now takes a comma-separated list (server side, since the review), so the picker asks for `manufactured,configurable` and keeps the local filter as a guard. No server change needed. No dedicated test.

### Buyers cannot clear delivery dates

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/purchasing/po_form.dart:48-51`
- Status: deferred

`PoDateField`'s doc says it has "a clear action" and that it reports null "when cleared" (`po_form.dart:13-15`). The widget only has the date button, and it calls `onChanged` only for a non-null pick (`:37-50`). Once a draft has an expected date, the form offers no way to remove it (`order_screen.dart:150`, `:186`).

Resolution: The server cannot clear the date: `UpdatePurchaseOrderInput.expected_delivery_date` is `Option<NaiveDate>` and `update` keeps the stored date when it is missing or null (`crates/purchasing/src/orders.rs`, `.or(po.summary.expected_delivery_date)`). A clear action needs a server flag such as `clear_expected_delivery_date` (the convention of other inputs), a regenerated OpenAPI document and Dart client; that is a server change with a full API build and was left for a follow-up. In 691c31c the `PoDateField` doc no longer promises a clear action.

### Receipt retries can book stock twice

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/purchasing/receive_dialog.dart:177-182`
- Status: fixed (a6c1098, PR #294)

`ReceiveGoodsInput` has no client id (`crates/purchasing/src/receipts.rs:54-70`), and the purchasing crate has no idempotency key anywhere (`grep client_id crates/purchasing` finds nothing). The server locks the PO and checks the remaining quantity (`receipts.rs` around the `orders::lock` call and the "only {} remaining" check). That only stops a duplicate that would exceed the order. The dialog re-enables Submit after any error (`receive_dialog.dart:184-190`). If a partial receipt commits but the reply is lost, a retry books it a second time. This could be fixed the same way field and packages already work, with a client id on the receipt.

Resolution: Already fixed on branch `fix/qa-inventory-production` (PR #294, commit a6c1098): receipts take an optional client `id`, sent by the Flutter receive dialog and the web UI, so a retry returns the first receipt instead of booking it again. Not redone here.

### Invalid numbers are silently saved as defaults

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/production/work_centres_page.dart:210`
- Status: fixed (691c31c)

Confirmed at `work_centres_page.dart:210` (capacity becomes 1), `receiving_page.dart:87` (parcel count becomes 1), `contract_screen.dart:83` and `:86` (interval becomes 1, lead days become 14), and `planning_settings_page.dart:108-109` (15 and 120 minutes). Unparsable input such as `1.5` or `abc` is replaced without a message. Out-of-range values (0 or negative) are refused by database checks (`migrations/20270107000001_incoming_packages.sql:18`, `20270205000001_production_routings.sql:23`, `20261111000001_field_service_completion.sql:64`, `:68`). So the real issue is the silent substitution, not saving invalid data.

Resolution: Work centre capacity, parcel count, visit interval, lead days and estimated minutes, travel buffer and default job length refuse a value that is not a whole number with "Not a valid number" (`cfgInvalidNumber`, already in the five languages) and send nothing; an empty field keeps its default. Test: the work centre test now types `1.5` first and expects the message and no request.

### Failed repair notes lose the draft

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/repairs/repair_screen.dart:115-118`
- Status: fixed (691c31c)

`_run` returns nothing and keeps `ok` to itself (`repair_screen.dart:61-74`). `_addNote` calls `_note.clear()` unconditionally after it (`:117`), so a failed save throws away the text the user typed.

Resolution: `_run` returns whether the action succeeded and `_addNote` clears the field only then. Test: `a note the server refuses stays in the field`.

### Rechecks can leave stale repair details

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/repairs/repair_warranty_section.dart:98-101`
- Status: fixed (691c31c)

After a successful recheck, `getRepair` is awaited outside `runAction`, with no catch (`repair_warranty_section.dart:98-101`). If that read fails, the section shows the new warranty while the parent keeps the old details. The error is never shown to the user. Low impact. The next load corrects it.

Resolution: The follow-up `getRepair` after a recheck is caught and its error shown in a snackbar; the next load still corrects the details.

### Count dialogs leak controllers and can throw

- Level: informational · Maintainability
- Location: `app/lib/features/inventory/counts_page.dart:136-139`
- Status: fixed (691c31c)

`_NewCountDialogState` owns `_note` and `_AddLineDialogState` owns `_qty` and `_lot`, but neither class has a `dispose` (`counts_page.dart:105-108`, `:596-600`). The catch in `_create` calls `setState` with no `mounted` check (`:130-135`), while the success path does check it (`:129`).

Resolution: Both dialogs dispose their controllers and the catch in `_create` checks `mounted`.

### Offline uploads exceed the storage cap

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/field/offline/offline_queue.dart:293-296`
- Status: dismissed (callers serialise submits; a duplicate id is harmless)

The check-then-append gap is real (`offline_queue.dart:285-316`). But every caller sets `_busy` and disables its button before calling `submitWrite` (for example `job_extras.dart:320-327` and `signature_dialog.dart:191-196`), so a double tap cannot overlap. Even if it did, a duplicate id would do no harm. The server accepts it twice (ADR 0006/0022). `_remove` drops every copy (`:441`), and `_load` skips repeats (`:197`). Overrunning the soft cap would take two attachment saves at once, and the excess is at most one file of 3 MB or less.

### Shipping briefly allows another action

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/delivery/delivery_screen.dart:225-232`
- Status: dismissed (server serialises transitions on the note)

The buttons do come back on during the closure check between save and ship (`delivery_screen.dart:226`, `:282-289`). The server locks the note row (`crates/delivery/src/notes.rs:948`, `FOR UPDATE OF n`) and refuses ship or cancel unless the note is `planned` (`notes.rs:840-841`). A competing action gets a 409 shown as a snackbar, so the note cannot end up shipped and cancelled at once. At most the user sees an error message.

### Tracked receipts omit required details

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/purchasing/receive_dialog.dart:76-80`
- Status: dismissed (server requires lot and serial numbers)

The server reads each product's tracking mode itself. It refuses a lot-tracked line without a lot number (`crates/purchasing/src/receipts.rs:274-291`) and a serial-tracked line whose serial count does not match (`receipts.rs` serial block after it). The refusal appears inline in the dialog (`receive_dialog.dart:184-190`). Stock is never booked without the details. What remains is a UX limit: if the product lookup failed, the lot or serial field is hidden, so the user cannot enter the number the server asks for without reopening the dialog.

### Supplier prices can block orders

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/purchasing/supplier_price_dialog.dart:74-75`
- Status: dismissed (stored prices are non-negative with 4 decimals)

The server refuses negative supplier prices (`crates/purchasing/src/supplier_products.rs:66-67`). The column is `numeric(15, 4) ... CHECK (unit_price >= 0)` (`migrations/20270109000001_purchasing.sql:37`), so PostgreSQL rounds any extra decimals to four. A stored price that pre-fills a goods line (`goods_picker.dart:73`) therefore always passes `buildPoLines` (`po_lines.dart:131-132`).

### Repair photo uploads fail silently

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/repairs/repair_screen.dart:120-123`
- Status: dismissed (the gallery wraps onAdd with busy state and an error snackbar)

`PhotoGallery._add` sets its own busy flag, awaits `onAdd`, shows "photos added" on success and an error snackbar on failure (`app/lib/shared/photos.dart:224-243`). So a failure is not silent. A minor gap remains: after a partial failure, `_load` is skipped (`repair_screen.dart:121-126`), so the photos that did upload only appear on the next refresh.
