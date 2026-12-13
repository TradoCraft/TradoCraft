# Qodo review: crates/portal

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `crates/portal`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Disabled sessions can come back

- Level: remediation_recommended · Security
- Location: `crates/portal/src/session.rs:77-78`
- Status: fixed (08ff539)

The session extractor only filters out a session while the contact or customer is disabled; it does not revoke it. For the contact this is handled: switching off `active` or `portal_access` revokes the contact's sessions (`crates/crm/src/contacts.rs:648-656`). Deactivating the customer (`crates/crm/src/lib.rs:563-590`) revokes nothing, so if the customer is set active again within the 24-hour session lifetime, the old bearer tokens of its contacts work again without a new login.

Resolution: Saving a customer as inactive (`update_customer_row`, used by the customer form and the import) now revokes the open portal sessions of all its contacts, as switching off a contact's access already did, so setting the customer active again does not bring them back. Test: `deactivating_a_customer_revokes_sessions_that_reactivation_does_not_restore`.

### Concurrent link clicks can fail sign-in

- Level: remediation_recommended · Reliability
- Location: `crates/portal/src/lib.rs:261-264`
- Status: fixed (fba797e)

`create_session` first marks the submitted link used (row lock on that link), then marks all other unused links of the same contact and company used (`crates/portal/src/lib.rs:232-264`). If a contact has two valid links (sent more than 60 seconds apart) and both are redeemed at the same time, each transaction holds its own link and waits for the other's, and PostgreSQL aborts one with a deadlock error. The loser gets a server error instead of a clean 401; impact is small. Voiding the other links first would not help: each transaction could then lock the other's link and wait for its own. The links have to be locked in one fixed order, or the redemptions serialised before either updates a link.

Resolution: `create_session` now takes the contact's login-link advisory lock (the one link requests already use) before it marks any link used, so a second redemption waits and then finds its link void (401). Test: `two_valid_links_redeemed_at_once_sign_in_once_without_an_error`.

### Login replies reveal portal membership

- Level: remediation_recommended · Security
- Location: `crates/portal/src/lib.rs:67-69`
- Status: fixed (dedc8dc)

The endpoint promises the same 202 for every address, but unknown or ineligible addresses return after one or two queries while eligible ones also take an advisory lock, run the throttle check, a `DELETE`, an `INSERT`, load mail texts and enqueue the mail (`crates/portal/src/lib.rs:91-148`). The response time differs, and any error in those later steps (for example mail enqueue) is returned as an error instead of 202, which only happens for eligible addresses. Both let a caller tell portal users apart from other addresses.

Resolution: `request_login_link` now always answers 202: the work for an eligible address runs in `send_login_link`, whose errors are logged instead of returned, and every answer waits until at least 250 ms after the request arrived, longer than sending a link takes. Test: `a_failed_login_mail_still_answers_202_after_the_same_delay`.

### Customers receive broken login links

- Level: remediation_recommended · Correctness
- Location: `crates/portal/src/lib.rs:132-133`
- Status: fixed (dedc8dc)

The login link is built by text concatenation, `<portal_url>/login#token=...`, after only a non-blank check (`crates/portal/src/lib.rs:87`, `:133`). A `portal_url` with a query or fragment produces a broken link. This is operator configuration and the documented value is a bare origin (`docs/wiki/Customer-Portal-Setup.md:31`), so impact is low; note also that no API at this commit writes or validates `core.companies.portal_url` at all (the column is added in `migrations/20261106000001_contacts_portal.sql:93` and only read elsewhere).

Resolution: The link is built on `core::cors::portal_base`, which accepts only an http(s) address with a host and no credentials, query or fragment (trailing `/` removed). Any other `portal_url` is treated like a missing one: no link is sent and a warning is logged. No API writes `portal_url`, so there is no write-time check to add. Tests: `no_login_link_is_built_on_a_portal_url_with_a_query_or_fragment`, `portal_base_refuses_addresses_links_cannot_be_appended_to`.

### Customers cannot reach the portal

- Level: action_required · Correctness
- Location: `crates/portal/src/lib.rs:894-896`
- Status: dismissed (router is mounted by both servers in the full tree)

The router is merged into the customer-facing server at `apps/portal-api/src/lib.rs:70` and into the staff API at `apps/api/src/lib.rs:179`. Those apps were outside the submitted scope.

### Former customers retain company access

- Level: action_required · Security
- Location: `crates/portal/src/session.rs:75-78`
- Status: dismissed (no code path removes customer terms)

The scenario needs a `crm.customer_terms` row to be deleted while the contact and customer stay active. The application only inserts or upserts these rows (`crates/crm/src/lib.rs:513-517`); no code outside tests deletes them, and no migration cascades them. Ending a customer relationship is done by deactivating the customer or the contact, which both checks cover (see the open session finding for the customer revocation gap).

### Fresh databases cannot serve logins

- Level: action_required · Reliability
- Location: `crates/portal/src/lib.rs:100-103`
- Status: dismissed (tables are created by a tracked migration)

`portal.login_links` and `portal.sessions` are created in `migrations/20261106000001_contacts_portal.sql:95-117`, with the `company_id`, `used_at` and `revoked_at` columns the queries use. The root `migrations/` folder was outside the submitted scope.

### The portal crate cannot build

- Level: action_required · Reliability
- Location: `crates/portal/Cargo.toml:4-7`
- Status: dismissed (workspace manifest is tracked in the full repository)

`crates/portal/Cargo.toml` inherits from the root `Cargo.toml`, which lists the crate at `Cargo.toml:21`. The workspace manifest was outside the submitted scope.

### Customers can pick a language the company lacks

- Level: remediation_recommended · Correctness
- Location: `crates/portal/src/lib.rs:339-344`
- Status: dismissed (by design: stored person languages accept any ISO 639-1 code)

The content-language rules state that a stored language of a person takes any ISO 639-1 code, and only company publishing settings must be one of the company's languages; pickers offer the company's list (`crates/core/src/languages/mod.rs:5-12`). The staff contact form applies the same check (`crates/crm/src/contacts.rs:474-480`). Content in a missing language goes through the fallback chain in the same module.
