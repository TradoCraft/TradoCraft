# Qodo review: crates/crm, crates/chatter, crates/kb, crates/todo, crates/documents

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `crates/crm`, `crates/chatter`, `crates/kb`, `crates/todo`, `crates/documents`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Public readers can see private edits

- Level: action_required · Security
- Location: `crates/kb/src/reader.rs:315`
- Status: fixed (9b687df)

`reader::read` checks visibility and status in one statement (`crates/kb/src/reader.rs:304-314`) and then loads the texts by entry id alone in a second statement (`crates/kb/src/reader.rs:315`, `crates/kb/src/model.rs:256-265`). The two statements run on a plain pooled connection with no transaction, so under READ COMMITTED each one gets its own snapshot. A staff edit updates visibility and replaces the texts in one transaction (`crates/kb/src/staff.rs:714-721`). If it commits between the two reads, the public endpoint returns the new text of an entry that is now internal, and the response is publicly cached for 5 minutes (`crates/kb/src/public.rs:25`, `:206-226`). The race is real but the window is very small, and it needs a `kb.admin` changing a published entry's visibility at the moment of a public read. That is closer to remediation_recommended than action_required. Fix: load the texts in the same statement as the visibility check (join on `kb.entries` with the same filters), or run both reads in one REPEATABLE READ transaction.

Resolution: the texts are loaded by a statement that joins `kb.entries` and repeats the company, visibility and status filters, so an entry made internal between the two reads returns 404 instead of its new text. Test: `a_public_read_never_returns_text_of_an_entry_made_internal_meanwhile` (holds a lock on `kb.entry_texts` to force the interleaving).

### Mailings can send unshareable PDFs

- Level: action_required · Security
- Location: `crates/kb/src/mail_merge.rs:504-505`
- Status: fixed (28ca6bb)

The mail-merge preview and the outbox insert only require the revision to be published (`crates/kb/src/mail_merge.rs:198-205`, `:497-506`). They never check `customer_shareable`, the flag a library administrator sets per revision (`crates/kb/src/documents.rs:274-295`, default false in `migrations/20270311000002_helpdesk_library_customer_sharing.sql:2`). Helpdesk replies do check it at attach time and again in the worker (`crates/helpdesk/src/attachments.rs:53`, `:320`, `crates/helpdesk/src/mailer.rs:272`). So a user with mail-merge send rights can mail a revision to every customer even though the administrator never approved it, or revoked approval, for sharing. ADR 0098 §5 describes the flag only for helpdesk replies and §6 says just "a published document revision", so this may be a gap in the policy rather than a slip in the code. But the flag's meaning ("customer shareable") and the much larger audience of a mailing both argue for enforcing it. The sender is an authorised staff user, so this is not an outsider exposure, and remediation_recommended would fit better. Fix: add `AND r.customer_shareable` to both queries, or record in ADR 0098 why mailings are exempt.

Resolution: the mail-merge preview and the outbox queries require `r.customer_shareable`, like the other customer-facing paths, and ADR 0098 §6 says so. The mailing page lists only shareable documents and revisions; the e2e spec and the API test setups now approve sharing first. Test: a published revision without customer approval gives 404 until sharing is enabled (`kb_documents.rs`).

### A saved position blocks new to-dos

- Level: remediation_recommended · Reliability
- Location: `crates/todo/src/routes.rs:434-435`
- Status: fixed (e19eeef)

`next_position` computes `max(position) + 1` on a PostgreSQL `integer` (`crates/todo/src/routes.rs:427-443`, column in `migrations/20270202000001_todo.sql:13`). Create and update accept any client `i32` position (`crates/todo/src/routes.rs:814-816`, `:929-934`). Once one sibling holds `i32::MAX`, every create or move into that list without an explicit position fails with an integer-out-of-range error (500). The impact is limited to the owner's own list and needs a crafted API value, because the app assigns positions itself. Fix: clamp or validate the position, or compute the next position in `bigint` and saturate.

Resolution: `next_position` computes `max(position) + 1` as bigint and saturates at `i32::MAX` in Rust; equal positions are ordered by creation, as the reorder tie-breakers already allow. Test: `a_sibling_at_the_largest_position_does_not_block_new_items`.

### Cleanup retries leave files behind

- Level: remediation_recommended · Reliability
- Location: `crates/chatter/src/cleanup.rs:27-30`
- Status: fixed (25d6cad)

`remove_orphans` deletes `chatter.message_files` links through the pool, so each delete autocommits (`crates/chatter/src/cleanup.rs:21-30`, `:46-53`). The freed file ids are kept only in memory until `release_files` runs at the end (`:56-59`). If any later statement fails or the worker stops in between, the links are gone and the next pass cannot find those `core.files` rows again. No other sweep deletes unreferenced `core.files` rows: the blob sweep only removes blobs whose key is missing from `core.files` (`crates/core/src/blob_store.rs:290-296`). So the file rows and their blobs leak for good. Fix: delete links and release files in one transaction per record kind, or have `release_files` sweep chatter-origin files that nothing references.

Resolution: `remove_orphans` deletes a record kind's orphaned links and releases their files in one transaction (stale uploads likewise), so a pass that fails leaves both for the next pass. Test: `a_failed_cleanup_pass_leaves_the_files_for_the_next_one` (cancels a pass blocked on the file row, then checks that the next pass removes the file).

### Deleted records hide live notifications

- Level: remediation_recommended · Correctness
- Location: `crates/chatter/src/routes.rs:1312`
- Status: fixed (25d6cad)

Both inbox queries apply `LIMIT 50` in SQL and only then drop rows whose record no longer resolves to a label (`crates/chatter/src/routes.rs:1301-1332`, `:1334-1356`). Until orphan cleanup removes them, rows for deleted records count towards the 50. The cleanup runs at most hourly (`apps/worker/src/main.rs:204`, `:344-357`) and can fail (see the finding above), so the inbox can show fewer live items than exist. The impact is small (a temporarily short inbox, and only past 50 entries). Fix: filter on record existence in SQL, or fetch more and truncate after filtering.

Resolution: a new `RecordKind::exists_condition` lets both inbox queries drop rows of deleted records in SQL, before `LIMIT 50`, so they no longer push live rows out of the page. Test: `rows_of_deleted_records_do_not_crowd_out_the_inbox`.

### Some price lists fail to export

- Level: remediation_recommended · Correctness
- Location: `crates/documents/src/price_list.rs:108`
- Status: fixed (8a4c792)

`sheet_name` runs `trim().trim_matches('\'').trim()` (`crates/documents/src/price_list.rs:100-109`). The last `trim()` can expose another apostrophe. For example `' 'Q1' '` becomes `'Q1'`, which `rust_xlsxwriter` rejects as a sheet name, and `render_xlsx` passes that error up with `?` (`:114-117`), so the whole export fails. The tests only cover titles without inner spaces (`:245-255`). This is an edge case in user-entered titles, so impact is low. Fix: loop trimming until stable, or trim whitespace before stripping apostrophes and strip again afterwards.

Resolution: `sheet_name` strips spaces and apostrophes together, and a title the spreadsheet library still refuses (such as "History") keeps the default sheet name instead of failing the export. Unit tests in `price_list.rs`.

### Contacts without email vanish from exports

- Level: remediation_recommended · Correctness
- Location: `crates/crm/src/contacts/import.rs:356-358`
- Status: dismissed (by design, now documented in 67af64e)

The export appends an inner `JOIN crm.contact_emails e ... AND e.is_primary` (`crates/crm/src/contacts/import.rs:354-360`), so contacts without a primary e-mail are left out without any warning. Such contacts are valid when portal access is off (`crates/crm/src/contacts.rs:510-514`), and `keys_of` already handles them with a LEFT JOIN and a `ContactId:` key (`crates/crm/src/contacts/import.rs:32-34`, `:78-96`). The exclusion may be deliberate, because `email` is the required key column (`:14`) and such rows could not import back (ADR 0067 §3 promises exports import back). But neither the code nor the ADR says so, and users lose those contacts from the file without being told. Fix: use a LEFT JOIN and export the `ContactId:` key, or document the exclusion.

Resolution: exporting them would break the round trip ADR 0067 §3 promises: `email` is the required import key, and a `ContactId:` placeholder would be lowercased on import and not match. A code comment in `contacts/import.rs` and a sentence in `docs/wiki/Import-Entity-Reference.md` now say that contacts without email are not exported.

### Concurrent stage changes silently overwrite each other

- Level: informational · Reliability
- Location: `crates/crm/src/opportunities.rs:339-343`
- Status: fixed (67af64e)

`change_stage` loads the row without `FOR UPDATE` and `set_stage` updates with `WHERE id = $1` only, with no expected version (`crates/crm/src/opportunities.rs:322-351`, `:619-628`). Ordinary updates lock the row and call `check_version` (`:527-542`). Two simultaneous stage changes both succeed, and the second one's audit and chatter entry records a stale `from` stage. The version trigger (`migrations/20270314000004_record_versions_more.sql:14`) does bump the version, so a later full edit with a stale version still gets 409. The impact is a misleading history entry; informational is right.

Resolution: a new `load_locked` reads the opportunity `FOR UPDATE` in `change_stage`, `mark_won` and `link_quotation`, so the second of two concurrent changes waits and records the stage the first one set. Test: `a_stage_change_records_the_stage_a_concurrent_one_set`.

### New assignees miss due reminders

- Level: remediation_recommended · Correctness
- Location: `crates/todo/src/routes.rs:1059`
- Status: dismissed (documented design in ADR 0061)

The code does what Qodo says: only a due-date change resets `reminded_at` (`crates/todo/src/routes.rs:1059`), and passing the assignee down to sub-items leaves it alone (`:1076-1083`). This is the specified rule, though: "Changing an item's due date resets `reminded_at` (a new date is a new deadline); other edits, reopening and handing it over do not" (`docs/adr/0061-todo-items.md:182-183`). Changing that is a product decision, not a bug.

### Price-list PDFs lack a template

- Level: remediation_recommended · Reliability
- Location: `crates/documents/src/price_list.rs:97`
- Status: dismissed (template exists in the full tree)

`templates/price_list.typ` is in the repository at the reviewed commit. It was outside the submitted scope.

### Customer names can inject mail headers

- Level: remediation_recommended · Security
- Location: `crates/kb/src/mail_merge.rs:296-297`
- Status: dismissed (the mail library encodes control characters in headers)

It is true that the rendered subject is not checked again after substitution (`crates/kb/src/mail_merge.rs:121` checks only the template, `:295-296` substitutes names). But every transport (SMTP, Graph, files) builds the message with lettre's `Message::builder().subject(...)` (`crates/helpdesk/src/mailer.rs:153`, `:364`, `:84-96`). In lettre 0.11.26 the header encoder only lets printable ASCII, space and tab through unencoded (`allowed_char` in `lettre/src/message/header/mod.rs:400-401`). CR and LF are RFC 2047-encoded, so they cannot start a new header. At worst a newline appears inside the decoded subject and in the history list, which is cosmetic.

### Failed image delete leaves an orphaned file

- Level: remediation_recommended · Reliability
- Location: `crates/kb/src/staff.rs:1059-1061`
- Status: dismissed (the blob sweep removes unreferenced blobs)

After the `core.files` row is deleted and committed, a failed `blobs.delete` is ignored (`crates/kb/src/staff.rs:1051-1061`). The blob is not stranded, though: the worker's hourly blob sweep (`apps/worker/src/main.rs:344-352`) deletes any stored blob older than a day whose key is not referenced by `core.files`, `core.import_files`, `core.mail_outbox` or `helpdesk.articles` (`crates/core/src/blob_store.rs:219`, `:290-307`). The 204 is therefore correct.
