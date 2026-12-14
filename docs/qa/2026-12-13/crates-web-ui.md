# Qodo review: crates/web-ui

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `crates/web-ui`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Portal tokens can go to the wrong host

- Level: action_required · Security
- Location: `crates/web-ui/src/pages/portal.rs:228-231`
- Status: fixed (9482592)

`on_exchange_session` copies `base_url` when it sends the one-time token (`crates/web-ui/src/pages/portal.rs:222-223`). When the reply arrives it stores the bearer token and calls `refresh_portal_data` (`:228-233`), which reads `base_url` again (`:142-143`). The same happens on every later portal request. The server field stays editable while the exchange is pending, because the sign-in forms stay visible until `is_signed_in` is true (`:551-586`). If the customer changes the field during that short window, the token from the first server is sent to the new address. The customer has to type a different server into the field themselves within a request's lifetime, so this is not action_required; remediation_recommended fits better. The fix is to store the URL used for the exchange with the token and use that URL for the rest of the session.

Resolution: When the exchange answers, the page sets the server field back to the address the one-time token was sent to, so the bearer token and every later portal request go to the server that issued it. The field is hidden once signed in.

### An old sign-in can undo sign-out

- Level: action_required · Security
- Location: `crates/web-ui/src/lib.rs:88-91`
- Status: fixed (9482592)

When the app starts, it checks the remembered session with `/me` in the background (`crates/web-ui/src/lib.rs:84-101`). While that check runs, the login page is not blocked: `session_restoring` is only read by `pages/incoming_call.rs:82`. If the user signs in by hand before the check finishes (`pages/login.rs:133-137`, which saves a new remembered session via `state.rs:134-139`), a late 401 calls `session_store::clear()` and deletes that new remembered login. If the user signs in and then signs out (`state.rs:142-150`) before the check finishes, a late success finds no session and restores the old stored account. Both cases need a sign-in to finish inside the lifetime of one start-up request, so the real-world severity is closer to remediation_recommended. The fix is to give the restore a generation number, or compare the stored session before acting on it.

Resolution: `AppContext` has a `session_epoch` that `start_session` and `sign_out` bump. The start-up check records the epoch and, if it changed by the time `/me` answers, only clears `session_restoring`: it neither clears the stored login nor restores the old session.

### Invoices can bill the wrong delivery

- Level: action_required · Correctness
- Location: `crates/web-ui/src/pages/finance/customer_billing.rs:365-368`
- Status: fixed (9482592)

`on_pick_delivery` starts a `get_delivery` request for each pick and applies every reply (`crates/web-ui/src/pages/finance/customer_billing.rs:355-399`). Nothing checks the reply against the current `picked_delivery`, and `spawn_api` has no ordering check of its own. The picker is not disabled while `busy` is true (`:1128-1136`). If the user picks delivery A and then B, and A's reply arrives last, `loaded_delivery` and `draft_lines` hold A while the picker shows B. `submit_new_draft` then sends A's note id and lines (`:405`, `:437-442`). The request is consistent with itself, so the server accepts it, and the result is only a draft, not a posted invoice. The lines shown in the form also belong to A, so an attentive user can see the mismatch. Remediation_recommended is the better level.

Resolution: `on_pick_delivery` takes a `RequestGuard` generation per pick (also for clearing the pick); a reply that is not the newest is dropped, so `loaded_delivery` and the draft lines always belong to the delivery the picker shows.

### Serials can go on the wrong line

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/pages/delivery/detail.rs:368-371`
- Status: fixed (9482592)

The serial-search effect writes each reply into the shared `serial_choices` list and never checks the line or query it was for (`crates/web-ui/src/pages/delivery/detail.rs:349-378`). Clicking a choice assigns it to the line whose picker is open now (`:819-823`). A late reply from line A's search can therefore offer A's serials in line B's picker, and an older query can overwrite a newer one. The server limits the damage: it rejects a serial that is not a unit of the line's product (`crates/delivery/src/notes.rs:679-691`). The wrong pick therefore fails on save unless both lines are for the same product.

Resolution: The serial search effect uses a `RequestGuard`, so only the newest search (line and query) fills `serial_choices`, and opening the picker for a line clears the previous choices.

### Edits drop unlisted translations

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/pages/price_lists/editor.rs:273-276`
- Status: fixed (94e4452)

The group and item modals build one field per language in `collect_languages`: the company's languages plus the zone languages, with nl/fr/en as a fallback (`crates/web-ui/src/pages/price_lists/editor.rs:100-127`, `:263-283`). On save, the title map is rebuilt from those fields only (`:318-325`). The server replaces the whole text set: `update` writes the group and then calls `replace_texts` (`crates/products/src/price_lists.rs:1269-1285`). A title in a language that is no longer in the company or zone list is therefore deleted, even if the user only changed the sort order. Such a title can exist after a language is removed or after an import. The fix is to keep the existing map's other keys when building the request.

Resolution: The group and item modals add a field for every language the existing title or description already has (`with_existing_languages`), so such a text is shown, kept on save, and can still be cleared on purpose. Test: `existing_texts_keep_their_language_field`.

### New article drafts overwrite each other

- Level: remediation_recommended · Reliability
- Location: `crates/web-ui/src/pages/kb_staff.rs:264`
- Status: dismissed (shared slot is the recovery key for an unsaved article)

Every unsaved article uses `Uuid::nil()` as its draft id (`crates/web-ui/src/pages/kb_staff.rs:262-267`), so all new-article drafts share one local-storage key per server, company and user (`crates/web-ui/src/components/editor_drafts.rs:48-51`). The server copy uses revision checks (`editor_drafts.rs:235-266`), but the local journal is simply overwritten. Two new articles being written at once in separate tabs replace each other's local draft, and recovery can load the other article's text. Impact is low: it needs parallel new-article editing by the same user. A fix is a per-editor random id for new articles.

Resolution: The nil id is what lets the editor find an unsaved new article again after a reload or crash, locally and on the server. A random id per editor would stop the overwrite between two tabs but make that recovery impossible, which is the reason the drafts exist. Two new articles written at the same time by the same user is rare, and recovery only loads a draft while the editor still holds what it opened with.

### Search keeps disabled-module results

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/components/global_search.rs:372-375`
- Status: fixed (9482592)

The live-search effect tracks only `open` and `query`. It reads the session untracked (`crates/web-ui/src/components/global_search.rs:358-401`), and the result memo shows `entity_groups` whenever the query is unchanged (`:403-418`). After the modules page saves and `refresh_me` updates the session (`crates/web-ui/src/pages/admin/modules.rs:347-355`, `components/async_ops.rs:116-145`), results fetched earlier stay listed until the query changes. These results came from the server under the permissions that were valid at the time, and the server enforces the new module set on any follow-up request, so nothing new is exposed. The only effect is a stale link to a page that will refuse. Informational is the better level.

Resolution: The live-search effect now reads the session tracked, so a session change (modules saved through `refresh_me`, sign-out) runs the search again under the new session or clears the results.

### Slow language load shows wrong translations

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/i18n.rs:114-119`
- Status: fixed (9482592)

`load_catalogue` writes every reply to `i18n.catalogue` and never checks that it is for the language selected now (`crates/web-ui/src/i18n.rs:105-120`). Switching to English clears the catalogue at once (`:107-109`), but a reply still pending for the earlier language then fills it again. Quick switches between two languages have the same problem. The picker (`:151-154`) then shows one language while the texts are in another. This is a cosmetic, low-impact issue. A fix is to compare `i18n.language` with the requested language before storing the reply.

Resolution: `load_catalogue` drops a reply when `i18n.language` is no longer the language it asked for.

### Tutorial 'Finish' button does nothing

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/tutorial.rs:98-102`
- Status: fixed (94e4452)

On the last step of the last chapter, `next_step` marks the chapter completed but changes neither the indices nor `active` (`crates/web-ui/src/tutorial.rs:87-103`). The overlay labels that button "Finish" (`crates/web-ui/src/components/tutorial_overlay.rs:69-70`) and connects it to `next_step` (`:200-206`). The narrator therefore stays on screen after "Finish", and the user has to close it some other way. The fix is to set `active = false` (or call the close path) when there is no next chapter.

Resolution: `next_step` on the last step of the last chapter marks it completed and pauses the narrator, like `skip_chapter`. Test: `finish_on_the_last_step_closes_the_narrator`.

### Orders and quotations beyond 50 are unreachable

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/pages/orders.rs:206-207`
- Status: fixed (94e4452)

Both list pages always request `limit: Some(50), offset: Some(0)` (`crates/web-ui/src/pages/orders.rs:203-208`, `crates/web-ui/src/pages/quotations.rs:503-504`) and only show the total (`orders.rs:275-276`). Neither page has any paging state. The free-text search (`orders.rs:204`, `:315-320`) can still find a specific record, so records are hard to browse rather than completely unreachable.

Resolution: Both lists keep an offset and show the shared `phase2::pager` when there is more than one page; changing the search or status returns to the first page. The server already paged.

### Field job start can overwrite another job

- Level: remediation_recommended · Reliability
- Location: `crates/web-ui/src/pages/field/job_detail.rs:186-192`
- Status: fixed (9482592)

The first load checks both the guard and `job_id` before it applies a reply (`crates/web-ui/src/pages/field/job_detail.rs:158`). `start_job` and `reopen_job` call `detail.set(Some(updated))` with neither check (`:176-221`). If the user navigates to another job before the reply arrives, the page shows the previous job's data under the new job id. The fix is to compare `job_id` with the captured id, as the first load does.

Resolution: Every action on the page (start, reopen, task, work log, part, equipment, photo, signature, report) now drops its reply when `job_id` is no longer the job it was sent for, as the first load and complete/cancel already did.

### Photo upload can leave the package page stuck busy

- Level: remediation_recommended · Reliability
- Location: `crates/web-ui/src/pages/packages/mod.rs:484-496`
- Status: fixed (9482592)

`busy` is a single page-level signal (`crates/web-ui/src/pages/packages/mod.rs:89`) and is also used by the "Save package" form (`:834-837`). The upload sets it to true (`:464`) but resets it only when the detail panel is still active (`:477-497`). If the panel was closed or switched to another package first, nothing resets it, and the buttons stay disabled until the page is reloaded. The open-package action has the same pattern (`:335-358`), as do the actions at `:377-398` and `:409-431`. The fix is to always clear `busy` and keep only the detail updates conditional.

Resolution: The open, close, unlink-repair and photo-upload replies always clear `busy`; only the detail update and messages stay conditional on the panel still showing that package.

### Invalid favorite quantity is silently saved as 1

- Level: informational · Correctness
- Location: `crates/web-ui/src/pages/favorites.rs:141`
- Status: fixed (94e4452)

Text that is not a number is replaced by 1 without a message (`crates/web-ui/src/pages/favorites.rs:141`). The second half of the finding does not hold: the server rejects zero, negative and oversized quantities (`crates/sales/src/favorites.rs:369`). Only the silent fallback to 1 remains.

Resolution: An empty quantity still means 1; any other text that is not a number is refused with "Quantity must be a number."

### Admin can lock users out with one click

- Level: informational · Reliability
- Location: `crates/web-ui/src/pages/admin/users.rs:741-748`
- Status: fixed (94e4452)

"Remove link" removes the user's OIDC subject in one click with no confirmation (`crates/web-ui/src/pages/admin/users.rs:752-758`). The catalogue "Remove" button deletes at once (`crates/web-ui/src/pages/admin/translations.rs:140-141`). Deactivation needs two steps (clear the Active box, then save), and the server refuses to let an admin deactivate their own account (`crates/core/src/admin.rs:596`). Both one-click actions can be undone by an admin (link the subject again, or import the catalogue again), so informational is right.

Resolution: "Remove link" and the catalogue "Remove" button now open a `ConfirmDialog` that says what the removal does; only the confirm button sends the request.

### The web crate cannot build as supplied

- Level: action_required · Correctness
- Location: `crates/web-ui/Cargo.toml:3-6`
- Status: dismissed (partial-tree artifact: workspace and sibling file exist)

The root `Cargo.toml` defines `members = ["apps/*", "crates/*"]` (line 3), `[workspace.package]` (line 5) and `tradocraft-api-client` (line 12), so the inherited metadata and dependencies resolve. The `#[path]` module at `crates/web-ui/src/i18n.rs:167-168` points to `crates/core/src/languages/names_table.rs`, which exists in the full tree.

### Three save forms block the build

- Level: action_required · Correctness
- Location: `crates/web-ui/src/pages/quotations.rs:335-338`
- Status: dismissed (Create and Update requests are type aliases of one struct)

`CreateProductRequest` and `UpdateProductRequest` are both `ProductInput` (`crates/api-client/src/products.rs:151`, `:154`). The customer pair are both `CustomerInput` (`crates/api-client/src/customers.rs:84`, `:87`), and the quotation pair are both `QuotationInput` (`crates/api-client/src/sales.rs:369`, `:372`), which implements `Default` (`:345`). The mixed names type-check, and passing the same value to both create and update is correct. The api-client crate was outside the scope.

### Quotation edits omit saved prices

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/pages/quotations.rs:65-68`
- Status: dismissed (ordinary lines cannot carry an entered price)

The server accepts `unit_price` only for price-on-request products. For an ordinary product it returns a validation error ("has a list price; a price can only be entered for a price-on-request product"), and without one it uses the zone list price (`crates/sales/src/service.rs:343-352`). An "explicitly priced ordinary line" therefore cannot exist. Leaving the field empty for those lines is required, and sending it would be rejected. `from_line` keeps the price in the one case where it is stored, a confirmed price-on-request line (`crates/web-ui/src/pages/quotations.rs:65-69`).

### MRP 'All statuses' filter shows no proposals

- Level: remediation_recommended · Correctness
- Location: `crates/web-ui/src/pages/mrp.rs:63-64`
- Status: dismissed (server treats `status=all` as no filter)

`list_proposals` maps `"all"` to `None` (`crates/mrp/src/routes.rs:202-203`), and `None` turns off the status condition in the query (`:234`, `$2::text IS NULL OR ...`). Sending `status=all` is the intended way to list every status, and an empty status would instead default to `open`.
