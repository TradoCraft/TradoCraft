# Qodo review: Flutter app shell

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `app/lib/main.dart`, `app/lib/app`, `app/lib/core`, `app/lib/framework`, `app/lib/shared`, `app/lib/portal`, `app/lib/features/{login,setup,home,admin}`
- Mode: `--full --deep`
- Reviewed as a partial tree (no generated client in `app/lib/api`, no server in `apps/` or `crates/`). Each finding below was checked against the full tree at the reviewed commit, including the recent company-pinning and offline-write commits (a27af6d5, d61299a4, c57ed073, 1c66ab63, 3d1944ab, 948d8e83, a8691ce4, 8b2b66ef). None of those commits touch the code behind these findings.

## Findings

### Writes can hit the old server

- Level: action_required · Correctness (overstated: remediation_recommended)
- Location: `app/lib/app/environments.dart:418-421`
- Status: fixed (e576cfb)

`switchTo` sets `activeId` to the target first (`app/lib/app/environments.dart:418`) and awaits `_persist()` (`:419`) before it calls `signIn(target.session)`. `dioProvider` is built from `sessionProvider` (`app/lib/app/api.dart:13-21`), so for the length of that save the banner and switcher show the new environment while the screen still on display sends requests, writes included, to the previous server with that server's own credentials. Credentials do not leak, because the old token only goes to the old server. The second race also holds. Say switch A is waiting on its save when switch B runs to the end. A then signs in to its own session, and `_followSession` (`:295-320`) finds A's server in the list and makes A active again, so the user's later choice B is lost. Both races are only as wide as one secure-storage save, and the tabs are already closed (`:417`). The fix is either to swap the session before persisting or to drop a switch that has been overtaken (a generation counter, as `refreshActive` already uses).

Resolution: `switchTo` now calls `signIn` (which publishes the session before its first await) right after setting the active environment, and only then stores the list, so the banner, the switcher and the HTTP client change in one step. A switch that finishes late has nothing left to change, so it cannot undo a later one. Test: `switching moves the client before the list is stored` in `app/test/environments_test.dart`.

### Removed servers keep their credentials

- Level: remediation_recommended · Security
- Location: `app/lib/app/secret_store.dart:167-170`
- Status: fixed (e576cfb)

`remove` only rewrites the list (`app/lib/app/environments.dart:431-442`). `_setEnvironments` then writes or deletes `env_token:<id>` only for ids that are still in the list (`app/lib/app/secret_store.dart:157-183`), so a removed environment's bearer token stays in the platform secret store with nothing left pointing at it. Nothing reads it again unless a new environment later gets the same `env-N` id (`_freshId`, `environments.dart:330-336`), and `_setEnvironments` overwrites or deletes that entry when the new item is saved. The real cost is a token left behind after the user thought they had removed it.

Resolution: `SecureKvStore._setEnvironments` reads the ids of the list as stored before writing the new one and deletes `env_token:<id>` for every id that left the list. Test: `a removed environment takes its token with it` in `app/test/secret_store_test.dart`.

### Sign-in errors can follow navigation

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/login/login_page.dart:134-136`
- Status: fixed (e576cfb)

`SessionNotifier.signIn` publishes the session (`app/lib/app/session.dart:85`) before `SessionStore.save` runs, so the router's `signedIn` listener (`app/lib/app/router.dart:70-91`) can take the user away from `/login` while the save is still pending. If the save then throws, the catch block calls `setState` without a `mounted` check (`login_page.dart:136`; only the `finally` is guarded), which raises an error on a disposed state. The user stays signed in only in memory and sees no message. The token write itself rarely throws (`PlatformSecretStore.write` falls back to memory, `secret_store.dart:55-62`), but the plain-store writes can.

Resolution: The catch block of `_signIn` now checks `mounted` before `setState`. When the router has already left the page, the session stays in memory as before and the failed save is not shown; the next start then asks for a sign-in again.

### Purchasing detail links hit a dead end

- Level: remediation_recommended · Correctness
- Location: `app/lib/app/workspace.dart:340-343`
- Status: fixed (e576cfb)

`sectionOfDetail` maps `/purchase-orders/x` to `/purchase-orders` and `/goods-receipts/x` to `/goods-receipts` (`app/lib/app/workspace.dart:339-349`), but the router only has `/purchasing` and the two `:id` routes (`app/lib/app/router.dart:334-347`). `homeLocation` is only set when the shell builds at a non-detail location (`app/lib/app/shell.dart:238`). When such a link is the first page shown (opened cold, or reached after login through `next=`), `DetailPortal` opens the tab and then calls `go` with an undefined route (`workspace.dart:374-375`), and the main area lands on the router's not-found page. Every other detail prefix has a list route, and `suppliers` and `supplier-invoices` are already mapped (`:334-337`). Adding the two purchasing prefixes to `_sectionOfPrefix` fixes it.

Resolution: `purchase-orders` and `goods-receipts` were added to `_sectionOfPrefix`, so both fall back to `/purchasing`. Test: `a supplier detail falls back to the purchasing section` in `app/test/purchasing_suppliers_test.dart`.

### Search can open an outdated match

- Level: remediation_recommended · Correctness
- Location: `app/lib/core/navigation/global_search.dart:150-153`
- Status: fixed (e576cfb)

`_changed` only bumps `_seq` when the query is cleared (`app/lib/core/navigation/global_search.dart:151`), and it keeps `_groups` from the previous query, which `_rows()` still lists as selectable (`:194-204`). After an edit to another non-empty query, the old hits stay on screen during the debounce. A request for the old query that is still in flight passes the `seq != _seq` check (`:169`) and replaces the results, and pressing Enter (`_submit`, `:226-232`) opens a hit for the old text. Bumping `_seq` on every change, or clearing `_groups`, closes the gap.

Resolution: `_changed` now bumps `_seq` and clears `_groups` on every change, so an answer for the previous text is dropped and Enter cannot open one of its hits. Test: `hits of the previous text go away while typing` in `app/test/global_search_test.dart`.

### Supplier matches slow global search

- Level: remediation_recommended · Performance
- Location: `app/lib/core/navigation/global_search_model.dart:208-211`
- Status: fixed (6163fa7)

`/suppliers` has no `limit`. The server returns every matching supplier, with all columns (`crates/purchasing/src/suppliers.rs:120-146`, `crates/purchasing/src/routes.rs:53-68`), and the app keeps five of them (`global_search_model.dart:208`). `GlobalSearch.search` waits on all entities with `Future.wait` (`:254`), so one broad query, such as a single letter, holds back every group until the whole supplier list has arrived. The impact depends on how many suppliers a company has, usually hundreds rather than thousands. The fix is a `limit` on the endpoint.

Resolution: `GET /suppliers` takes an optional `limit` (clamped to 1 to 500; all suppliers when omitted, so the existing pickers are unchanged), and the global search asks for the five it shows. Server test in `suppliers_are_created_listed_updated_and_deactivated`.

### Reloaded boards show stale cards

- Level: remediation_recommended · Correctness
- Location: `app/lib/framework/views/kanban/kanban_controller.dart:91-94`
- Status: fixed (e576cfb)

`load()` voids pending pages with `moreToken += 1` (`app/lib/framework/views/kanban/kanban_controller.dart:81`), but `reloadColumn` (`:91-97`) neither bumps `moreToken` nor tags its own request. Suppose a `loadMore` is in flight when a move triggers `reloadColumn`: its page still passes the token check (`:153`), gets appended to the fresh first page, and `serverOffset` grows from the wrong base. Two overlapping reloads of the same column, for example two quick moves out of one column with `reloadAfterMove`, can also land out of order, and the older answer then overwrites items, total and offset (`:103-108`). The fix is a per-column sequence number in `reloadColumn` that also bumps `moreToken`.

Resolution: Each column has a `firstToken`. `reloadColumn` bumps it and `moreToken` and clears `loadingMore`, and `load` bumps it too, so a next page or an older first page that answers late is dropped. Test: `a reload drops a next page under way and an older reload` in `app/test/kanban_view_test.dart`.

### Sign-in tokens can go over plain HTTP

- Level: remediation_recommended · Security
- Location: `app/lib/features/login/login_page.dart:108-112`
- Status: fixed (e576cfb)

The login page builds the session straight from the typed address (`app/lib/features/login/login_page.dart:108-112`), and the probe sends `Authorization: Bearer` to it on the first `/me` (`app/lib/app/session.dart:31-36`, `app/lib/app/api.dart:13-21`). `isSecureServerUrl` (`app/lib/features/setup/setup_api.dart:130-139`) is only used for the setup bootstrap (`:186`). Nothing else in the app calls it, so a pasted API token goes over plain HTTP to a non-loopback host. The user chose the server, so the risk is someone on the network reading the token, not the token reaching the wrong server. Using the setup check here, or at least warning, would make the two consistent.

Resolution: The login page refuses token sign-in when `isSecureServerUrl` is false (https, or http to this machine only) and says why, before anything is sent. Development-user sign-in, which sends no secret, is unchanged. Test: `a token is never sent in clear text to another computer` in `app/test/login_page_test.dart`.

### Selected rows past 500 are dropped on reload

- Level: remediation_recommended · Correctness
- Location: `app/lib/shared/entity_list.dart:707-714`
- Status: fixed (e576cfb)

With rows selected, a same-query reload re-reads at most `_maxRefresh` = 500 rows (`app/lib/shared/entity_list.dart:205`, `:688`). `covered` treats `items.length >= limit` as full coverage (`:709`), so when more than 500 rows were loaded, selected ids past row 500 are pruned (`:713`) even though those rows still exist, and `_emitSelection` publishes the smaller set. The grouped path does the same: the refresh is capped at 500 (`:576`) and `_pruneGroupSelection` prunes against the capped rows (`:544-553`). This needs ten or more "load more" pages plus a selection. A bulk action then covers fewer rows than the user picked, never more. The fix is to prune only when `limit` was not capped.

Resolution: When the refresh was capped, the rows loaded beyond the refreshed range are kept after the fresh rows (without duplicates), and pruning runs against that combined list. The grouped path does the same per group. The kept tail is as it was loaded and can be stale until the next full load; a bulk action still covers exactly the rows the user selected. Test: `a reload keeps selected rows past the most it re-reads` in `app/test/entity_list_columns_test.dart`.

### Restart can undo portal sign-out

- Level: remediation_recommended · Security (overstated: informational)
- Location: `app/lib/app/secret_store.dart:67-70`
- Status: fixed (e576cfb)

`PlatformSecretStore.delete` clears the memory copy and swallows a failure of the platform delete (`app/lib/app/secret_store.dart:65-72`). On the next start, `PortalTokenStore.load` reads the platform value again (`app/lib/portal/portal_state.dart:31-45`, `app/lib/portal/portal_main.dart:25`). Sign-out first calls `endSession` and ignores its errors (`app/lib/portal/portal_app.dart:192-197`), so the old session only comes back when the server call and the local delete both fail and the store is readable again later, within the session lifetime. On the portal's main platform (web, WebCrypto values in localStorage), a failed delete is unlikely. Reporting a failed delete, so the sign-out shows an error, would close it.

Resolution: `PortalTokenStore.save(null)` now checks that the token is really gone after the delete and throws otherwise. Portal sign-out still signs out in memory and then shows a message that the device could not forget the sign-in. `PlatformSecretStore.delete` itself is unchanged, because the app shell also calls it on every environment save. Test: `a token the device cannot forget is reported` in `app/test/portal_test.dart`.

### A stale tab changes which tab opens

- Level: informational · Correctness
- Location: `app/lib/app/workspace.dart:115-119`
- Status: fixed (e576cfb)

The saved `active` index counts positions in the unfiltered list, but `_restore` applies it to the list left after `isDetailLocation` has dropped invalid entries (`app/lib/app/workspace.dart:103-119`). One dropped tab before the active one shifts focus to the next tab, or to the main area when the index runs past the end. This is cosmetic. Picking the active entry before filtering fixes it.

Resolution: `_restore` resolves the saved index against the unfiltered list while filtering, so a dropped entry no longer shifts the focus. Test: `a dropped tab does not move the focus to another one` in `app/test/workspace_test.dart`.

### Portal login tokens enter server logs

- Level: remediation_recommended · Security
- Location: `app/lib/portal/portal_state.dart:66-67`
- Status: dismissed (no code path produces query-form login links)

The query fallback is real (`app/lib/portal/portal_state.dart:66`), but the only producer of login links writes the fragment form, `<portal_url>/login#token=...` (`crates/portal/src/lib.rs:133`). No server code, mail template or doc emits `?token=` for `/login`: the only other `?token=` is a separate unsubscribe page in `crates/web-ui`. A token would only reach the query string if someone rewrote the link by hand, and the token is single-use and expires within minutes (`crates/portal/src/lib.rs:44`, `:123`). Removing the fallback is still a cheap clean-up (the test at `app/test/portal_test.dart:115` would go with it).
