# Qodo review: crates/core

- Date: 2026-12-09
- Commit reviewed: `143f5ad12deb0f51aa6af1febc02879bb5e5b6e4` (branch `feat/supplier-calendar-screen`)
- Scope: `crates/core`
- Mode: `--full --deep`
- Reviewed as a partial tree. The missing-file findings below were checked against the full tree at the reviewed commit and the current checkout.

## Findings

### Workspace manifest missing from review input

- Level: action_required · Correctness
- Location: `crates/core/Cargo.toml:4-7`
- Status: dismissed (workspace manifest is tracked in the full repository)

`crates/core/Cargo.toml` inherits package metadata and dependencies from the root `Cargo.toml`. The workspace manifest was outside the submitted `crates/core` scope and is present at the reviewed commit and in the current checkout.

### Test fixtures missing from review input

- Level: action_required · Reliability
- Location: `crates/core/src/import/tests.rs:15-16`, `crates/core/src/languages/names.rs:41`
- Status: dismissed (all three fixtures are tracked in the full repository)

The reviewer reported missing inputs for the import and language parity tests. Both spreadsheets, `crates/core/tests/fixtures/import/foreign.xlsx` and `crates/core/tests/fixtures/import/foreign.ods`, and the Flutter source file `app/lib/l10n/language_names.dart` are present at the reviewed commit and in the current checkout.

### Workspace migrations missing from review input

- Level: action_required · Reliability
- Location: `crates/core/tests/tenant_query_scan.rs:112-114`
- Status: dismissed (workspace migrations and scanner inputs are tracked in the full repository)

`tenant_tables` reads the root `migrations/` directory, which is outside the submitted `crates/core` scope. The migrations and workspace source trees scanned against the baseline are present at the reviewed commit and in the current checkout.

### The scan misses lowercase SQL

- Level: remediation_recommended · Reliability
- Location: `crates/core/tests/tenant_query_scan.rs:479-483`
- Status: open

`scan_source` looks for uppercase SQL keywords in the original string even though it normalizes table names and `company_id` checks. When a tenant query uses lowercase or mixed-case SQL keywords, the check can pass without evaluating its tenant scope or requiring an allowlist entry.

### Member names change across companies

- Level: remediation_recommended · Security
- Location: `crates/core/src/admin.rs:594-594`
- Status: open

`update_admin_user` authorizes the edit against the active company’s membership but writes the display name to the global user record. If that person belongs to another company, the edit also changes their name on that company’s colleague list and profile.

### An old default blocks sign-in

- Level: remediation_recommended · Correctness
- Location: `crates/core/src/auth.rs:880-883`
- Status: open

`find_membership` selects only the default membership when a request omits the company header, and `assemble` rejects that record if it is inactive. Deactivating a default membership therefore makes headerless requests, including `/me`, fail even when the user still has another active company they could switch to.

### Local admins alter shared tax rates

- Level: action_required · Security
- Location: `crates/core/src/vat_rates.rs:417-417`
- Status: open

`create_vat_rate`, `update_vat_rate`, and `delete_vat_rate` use company-level `UsersAdmin` authority to change an installation-wide set of country rules. In a multi-company installation, an administrator of a secondary company can change the rates the resolver returns for every company using that country’s rules.

### Expired signing keys remain usable

- Level: remediation_recommended · Security
- Location: `crates/core/src/identity.rs:854-854`
- Status: open

`key_for` returns a cached signing key without checking freshness when a refresh is throttled, including after an attempted refresh has failed. Requests that arrive while the cache is expired and the throttle is still active can therefore pass verification with a key the refresh path has already refused to use.

### Disabled sign-in providers can return

- Level: remediation_recommended · Security
- Location: `crates/core/src/identity.rs:815-817`
- Status: open

`IdentityProviders::reload` reads enabled providers and publishes the result without serializing the read and publication across reloads. When administrative changes overlap, a slower reload can replace a newer registry with an older snapshot that still accepts a provider an administrator disabled or removed.

### Users can get unusable sign-in links

- Level: remediation_recommended · Correctness
- Location: `crates/core/src/identity_admin.rs:832-834`
- Status: open

`set_oidc_subject` checks the issuer on a pool connection before beginning its update transaction and does not take the provider lock. A concurrent provider deletion can commit between the check and the write, so the endpoint reports success for an identity binding the user cannot sign in with.

### Exported CSV headers split columns

- Level: remediation_recommended · Correctness
- Location: `crates/core/src/csv_io.rs:70-70`
- Status: open

`write_csv` joins header labels with commas without applying CSV field escaping. A label containing a comma, quote, or line break can change the exported column structure or cause the strict importer to reject the file.

### Blank records derail CSV imports

- Level: remediation_recommended · Correctness
- Location: `crates/core/src/csv_io.rs:229-234`
- Status: open

`detect_delimiter` treats a quoted empty first record as the header, but `parse_records` discards it as blank. If the actual header below it is semicolon-delimited, detection defaults to commas and the importer reads the header and data with the wrong separator.

### ODS size checks can overflow

- Level: remediation_recommended · Reliability
- Location: `crates/core/src/import/sheet.rs:728-731`
- Status: open

`scan_ods_content` multiplies file-supplied repeat counts by text sizes and adds them to the running total before comparing against the limit. If the expanded size exceeds the integer range, the scan can panic in checked builds or compare a wrapped total in unchecked builds instead of rejecting the workbook.

### Two admins can demote each other to zero

- Level: remediation_recommended · Reliability
- Location: `crates/core/src/admin.rs:574-577`
- Status: open

`update_admin_user` locks only the target membership with `FOR UPDATE`, then counts the company's remaining active administrators without serializing changes to other memberships. When two transactions concurrently demote or deactivate different administrators, each count can still see the administrator the other transaction is removing; the self-demotion guards do not stop two administrators from demoting each other.

### Orphan sweeper can delete just-uploaded files

- Level: remediation_recommended · Reliability
- Location: `crates/core/src/blob_store.rs:203-206`
- Status: open

`sweep_orphans` takes `pg_try_advisory_xact_lock(743902104)` and assumes ingest takes the matching shared lock, but no writer in the crate does. If a published blob crosses `min_age` before its `core.files`, `import_files`, or `mail_outbox` reference commits, the sweeper cannot see the pending reference and can leave an otherwise successful upload or queued attachment unreadable.

### Removed admins still get outage emails

- Level: remediation_recommended · Correctness
- Location: `crates/core/src/worker.rs:112-112`
- Status: open

`notify_admins` checks `u.active` and the membership's admin role but omits `uc.active`. When `update_admin_user` deactivates a membership for one company without deactivating the shared account, that membership still qualifies for worker-outage notices sent from that company's address.

### Bootstrap audit credits the new admin

- Level: informational · Observability
- Location: `crates/core/src/companies.rs:510-512`
- Status: open

The unauthenticated `bootstrap` handler records the `bootstrapped` event with `audit::record(&done.admin, ...)`, so the audit row's `user_id` is the administrator the request just created. The audit trail therefore shows that account as having set up the installation, even though it did not exist or sign in yet; `audit::record_system` exists for actions with no staff actor.

### Check-constraint errors expose database internals

- Level: informational · Security
- Location: `crates/core/src/error.rs:65-66`
- Status: open

`From<sqlx::Error>` maps every 23514 check_violation to `AppError::Validation(format!("value rejected: {}", db.message()))`, and the message is serialized to API clients. PostgreSQL's message names the internal relation and constraint (`new row for relation "..." violates check constraint "..."`), so database schema details reach any caller who hits a constraint.

