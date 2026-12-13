# Qodo review: crates/helpdesk

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `crates/helpdesk`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Former staff still get ticket emails

- Level: action_required · Security
- Location: `crates/helpdesk/src/collab.rs:421-424`
- Status: fixed (b147a8b)

`core.user_companies` has an `active` flag (`migrations/20270106000001_modules_users_admin.sql:7-9`), and deactivating a member keeps the row and leaves the user's watcher rows in place. `notify_watchers` (`collab.rs:420-426`) only checks `core.users.active` and never looks at the membership, so a user who was removed from this company but is still active elsewhere keeps getting ticket numbers and subjects by mail. `recipients_of` (`collab.rs:395-401`), used for escalation and delegation mail, joins the membership without `uc.active`, so it mails deactivated members too. Other helpdesk mail already checks both flags (`automail.rs:236-239`, `automail.rs:262`).

Resolution: `notify_watchers` now also requires an active membership of the company, and `recipients_of` (escalation and hand-over mail) joins the membership with `uc.active`. `ensure_active_member`, which checks escalation and hand-over targets, also checks `uc.active` now. Test: `deactivated_members_get_no_watcher_or_escalation_mail`.

### Outside senders can reopen tickets

- Level: action_required · Security
- Location: `crates/helpdesk/src/ingest.rs:233-236`
- Status: fixed (fc433e0)

Threading on the `[Ticket#...]` subject tag is the documented design (`docs/adr/0013-helpdesk-email-and-languages.md:12-14`), and ticket numbers are sequential, so anyone can reply onto a ticket, reopen it, notify watchers and fire `customer_replied` rules. The real problem is in the update at `ingest.rs:240-256`: when the ticket has no customer or contact yet, `coalesce` fills them in from whoever sent the reply. A sender whose address matches a CRM contact can claim a ticket that was opened by an unknown address. That ticket and its earlier mails then show up in that contact's portal (`portal.rs:97-99`).

Resolution: Threading on the subject tag stays as designed (ADR 0013), so a reply from another address is still added to the ticket and reopens it. It no longer fills in the customer, contact or quotation, though: those are only taken from a reply whose sender is the ticket's own `contact_email`. Test: `a_reply_from_another_address_does_not_claim_the_ticket`.

### Reassignments expose old messages

- Level: action_required · Security
- Location: `crates/helpdesk/src/tickets.rs:991-992`
- Status: fixed (5b1db17)

The portal shows every `email_in`, `email_out` and `portal_in` article of a ticket to its customer and, in `own` scope, to its contact (`portal.rs:83`, `portal.rs:97-99`). `update_ticket` (`tickets.rs:986-1007`) changes `customer_id` and `contact_id` without any check or warning, so all earlier correspondence and attachments become visible to the new customer or contact. `merge` (`extras.rs:362-385`) only checks that both tickets have the same customer: it moves articles from another contact's ticket, or from an internal ticket, into the target. Those articles are then shown to the target's contact in the portal. These are agent actions, but nothing tells the agent that the change shares the history.

Resolution: `merge` now refuses to merge an internal ticket with a customer ticket, and refuses a target with a contact unless the source has the same contact, so merging no longer moves messages to a person who could not see them before. Changing `customer_id` or `contact_id` in `update_ticket` is left as it is: it is an explicit agent correction (for example a wrong domain match), and the conversation belongs to the customer the agent links it to; blocking it would leave mismatched tickets impossible to correct. Test: `merge_keeps_internal_and_other_contacts_messages_apart_and_no_reply_predates_the_target`.

### Customers see unfilled email fields

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/automail.rs:320-321`
- Status: fixed (b713dd6)

Automation mail that uses a prepared answer is rendered with `render::render` (`automail.rs:320-321`). That renderer leaves an empty or unknown `{{placeholder}}` in the text on purpose, so an agent can fill it in (`render.rs:7-11`). The automation check (`render.rs:77-79`) only rejects unknown names, not values that are empty for the current ticket. So a ticket with no owner or no linked order sends `{{agent.name}}` or `{{order.number}}` to the recipient as literal text. The other unattended senders use `render_complete` and refuse in that case (`links.rs:795-796`, `sla_notice.rs:480-483`).

Resolution: Automation mail with a prepared answer is rendered with `render_complete`, like bundle replies and SLA notices. A placeholder without a value for the ticket stops the mail (logged, the loop guard is not consumed). Tests: `a_rule_sends_no_unfilled_placeholders_and_no_retired_template`, and `edited_template_placeholders_are_checked_before_the_mail_guard` now uses a text whose placeholders all have values.

### Double-clicking Create lead makes duplicate opportunities

- Level: remediation_recommended · Reliability
- Location: `crates/helpdesk/src/tickets.rs:1421-1426`
- Status: fixed (ce02ef8)

`create_lead` reads the ticket without a row lock (`tickets.rs:1387`, `load_ticket` has no `FOR UPDATE`) and checks `opportunity_number` before creating an opportunity. Two concurrent requests both pass the check and both create an opportunity. The second `UPDATE` (`tickets.rs:1418-1422`) has no `opportunity_id IS NULL` guard and simply overwrites the first, so one opportunity is left in the pipeline unlinked. Other ticket writers call `checklists::lock_ticket` first (for example `tickets.rs:921`).

Resolution: `create_lead` locks the ticket with `checklists::lock_ticket` before reading it, and the link `UPDATE` only applies while `opportunity_id IS NULL` (409 otherwise, which rolls back the new opportunity). Test: `creating_a_lead_twice_at_once_makes_one_opportunity`.

### Inactive users can own tickets

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/teams.rs:399-401`
- Status: fixed (b147a8b)

`check_company_user` (`teams.rs:129-131`), the owner check in `update_ticket` (`tickets.rs:974-976`) and the `set_owner` automation action (`automation.rs:601-604`) only test that a `core.user_companies` row exists. They ignore `core.users.active` and `user_companies.active`, so a deactivated user or member can still be made owner by hand or by an older rule. The ticket then sits with someone who can no longer sign in, and assignee mail to them is skipped (`automail.rs:256`).

Resolution: The assignment endpoint and the ticket form check a new owner with `collab::ensure_active_member` (active account and active membership); keeping the current owner is not re-checked, so a ticket of a former member can still be saved. The `set_owner` action and its rule validation check both flags too. `check_company_user` still checks team members only by membership, so a team that lists a former member can still be saved. Test: `deactivated_members_get_no_watcher_or_escalation_mail`.

### Late first replies become on time

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/sla.rs:574-575`
- Status: fixed (26551aa)

`sync` computes `first_response_due_at` as `created_at + window + paused` (`sla.rs:574`), where `paused` counts every finished pause on the ticket (`sla.rs:549-560`), including pauses that started after the first response. A late first reply that sets the ticket to `pending_customer` starts a pause. When the customer answers, the pause ends and its length is added to the first-response deadline. That can move the deadline past `first_response_at`, so the breach disappears from the ticket and from the breach counts (`sla.rs:399-406`).

Resolution: `sync` now adds to the first-response deadline only the pauses that started before `first_response_at`, cut off at that time; the resolution deadline still counts every pause. Pause seconds from before intervals were recorded (`legacy`) still count for both, as nothing else is known about them. Test: `waiting_after_a_late_first_reply_does_not_make_it_on_time`.

### Merged tickets show instant replies

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/extras.rs:400-406`
- Status: fixed (5b1db17)

`merge` sets the target's `first_response_at` to the earlier of the two tickets' values, but the target's `created_at` is unchanged. When an older, already answered ticket is merged into a newer one, the target gets a first response from before it was created. Reports then measure that ticket from `created_at` to `first_response_at` (`reports.rs:581-582`), which gives zero or no working time and makes average response times look better than they were.

Resolution: The source's first response only counts for the target when it is not earlier than the target's `created_at`; otherwise the target keeps its own. Test: `merge_keeps_internal_and_other_contacts_messages_apart_and_no_reply_predates_the_target`.

### Recipients can get duplicate emails

- Level: remediation_recommended · Reliability
- Location: `crates/helpdesk/src/mailer.rs:85-88`
- Status: fixed (dbc5e77)

The worker says that a send with an unknown outcome is never repeated (`mailer.rs:304-306`, and the same at `mailer.rs:458`), but only Graph's `SendUnknown` is treated that way. Any SMTP error, including a lost connection or a timeout after the message data was sent, counts as a retryable failure, and the article is sent again up to five times. The window is small, but in that case the customer gets the same reply or system mail twice.

Resolution: The SMTP transport first checks that the server answers (`test_connection`), so an unreachable server is still retried. A failure during the send itself is retried only for a server reply code (4xx, 5xx) or an error from before the message was sent (client, TLS). Any other error (lost connection, timeout, unreadable reply) is a `SmtpSendUnknown`, and the article or system mail is marked failed, as with Graph's `SendUnknown`. This costs one extra connection per SMTP send. Tests: `a_connection_lost_after_the_data_is_not_tried_again`, `a_refusal_or_an_unreachable_server_is_tried_again` (fake SMTP server).

### Reopenings go missing from history

- Level: remediation_recommended · Observability
- Location: `crates/helpdesk/src/tickets.rs:1751-1754`
- Status: fixed (61efcfa)

`set_status` records a `status` collaboration event (`tickets.rs:578-582`), but three paths change the status directly in SQL without one. These are `log_call` (`tickets.rs:1748-1756`), email ingestion (`ingest.rs:241-243`) and portal replies (`portal.rs:278`). When a customer mail, portal message or call reopens a waiting or closed ticket, the new article shows in the timeline but the status change does not.

Resolution: `collab::ticket_status` and `collab::record_status_change` read the status before the update and record a `status` event when it changed. E-mail ingestion and portal replies record it with the system as actor; `log_call` records it with the agent, for calls on an existing ticket. Tests: `the_timeline_merges_events_and_messages_in_order` (portal reopening) and `a_reply_from_another_address_does_not_claim_the_ticket` (mail reopening a closed ticket).

### Retired replies still get used

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/automail.rs:277-279`
- Status: fixed (b713dd6)

`automail::send` loads the rule's prepared answer with `answers::load` (`answers.rs:195-197`), which does not filter on `active`, and sends it. A rule saved before the answer was retired keeps mailing the retired text, and nothing warns about it. Bundle replies refuse inactive answers (`links.rs:580-581`), and the `apply_checklist` action skips inactive templates (`docs/adr/0093-helpdesk-ticket-checklists.md:45-48`). `render_answer` (`answers.rs:782`) has the same gap, but there an agent reads and edits the text before sending, so it matters less.

Resolution: `automail::send` refuses an inactive prepared answer, as bundle replies do; the mail is not sent and the failure is logged. `render_answer` is unchanged, because an agent reads and edits that text before sending. Test: `a_rule_sends_no_unfilled_placeholders_and_no_retired_template`.

### Tickets link to unrelated quotes

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/classify.rs:35-39`
- Status: fixed (0f3de49)

`find_quotation_numbers` rejects a match that has a letter or digit before it, but after it only rejects a digit (`classify.rs:32`, `classify.rs:37-38`). So `Q2026-00012X` matches quotation `Q2026-00012`. Ingestion then links that quotation and, for a new ticket, makes its creator the owner (`ingest.rs:317-318`). The lookup is limited to the sender's customer when that is known (`ingest.rs:138-140`), so this needs an unrelated Q-prefixed reference in the same format. That is unlikely, but the check is inconsistent and easy to fix.

Resolution: `find_quotation_numbers` now rejects any letter or digit directly after the number, as it already did before it. Test: `finds_quotation_numbers` (unit test) now includes `Q2026-00034X`.

### Tickets get the wrong checklists

- Level: remediation_recommended · Correctness
- Location: `crates/helpdesk/src/checklists.rs:377-380`
- Status: dismissed (team and category are labels by design)

The accepted design says a template's team and category "only describe where a template fits: nothing is applied automatically because of them" (`docs/adr/0093-helpdesk-ticket-checklists.md:35-36`). An agent or a rule can apply any active template on purpose, so not comparing team or category in `apply_template_to_ticket` is intended. The close gate only blocks on items someone chose to add.
