# Qodo review: app/lib/features (helpdesk, kb, todo, finance, reports, tutorial)

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `app/lib/features/helpdesk`, `app/lib/features/kb`, `app/lib/features/todo`, `app/lib/features/finance`, `app/lib/features/reports`, `app/lib/features/tutorial`
- Mode: `--full --deep`
- Reviewed as a partial tree. Qodo saw only these feature folders, not `app/lib/shared`, `app/lib/framework`, the generated client in `app/lib/api` or the server. Each finding below was checked against the full tree at the reviewed commit, including the server handlers in `crates/helpdesk`, `crates/kb`, `crates/finance` and `crates/reports`.

## Findings

### Replies keep the former contact address

- Level: action_required · Security
- Location: `app/lib/features/helpdesk/ticket_screen.dart:709`
- Status: fixed (ec3d608)

`_apply` fills the reply's To field with the contact e-mail only when the field is empty (`ticket_screen.dart:709`). If the agent saves a new contact (`ticket_screen.dart:841-857`), or a colleague changes it and a live refresh applies it, To keeps the old address. The server does not fix this: when `to` is not empty it sends to exactly the submitted addresses and does not compare them with the ticket contact (`crates/helpdesk/src/tickets.rs:1219-1243`, stored at `:1292`). The bug is real, but action_required is too high. The To field is shown and editable above the message (`ticket_screen.dart:1449-1457`), so the agent sees the stale address before sending. remediation_recommended fits better.

Resolution: `_apply` now replaces the To field when it is empty or still holds the previous contact's address, so it follows a contact change (saved here or applied live). Addresses the agent typed stay. Test: `a sent reply keeps unsaved properties and follows a new contact` in `app/test/ticket_screen_test.dart`.

### Agents lose edits made during sending

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/helpdesk/ticket_screen.dart:927-930`
- Status: fixed (ec3d608)

`_send` reads the body, subject and attachments when the request starts (`ticket_screen.dart:899-925`). After it succeeds it clears whatever the composer holds at that point (`:926-935`). Only the Send button and the library-PDF controls are disabled while `_busy` (`:1504`, `:1554`). The editor (`:1474-1487`) and the `AttachmentComposer` (`:1494-1501`) stay editable, so text typed or files added during the request are dropped without being sent. The window is short (one request, plus the presence check for replies), so impact is low.

Resolution: The To/Cc/Subject row, the message editor and the attachment composer are locked (`lockRecordEditing`) while `_busy`, so nothing can be typed or attached between taking the payload and clearing the composer.

### Sending discards unsaved ticket edits

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/helpdesk/ticket_screen.dart:789-791`
- Status: fixed (ec3d608)

After a reply or note, `_run` passes the server's ticket to `_apply` (`ticket_screen.dart:789-791`). `_apply` overwrites subject, contact, status, priority, owner, links and the rest of the property form (`:684-709`). Live refreshes avoid this: they merge the fresh ticket with the user's unsaved edits and ask when the two conflict (`:389-430`). The send path skips that merge, so property edits the agent made but did not save are silently replaced by the server values.

Resolution: After a reply or note, `_run` uses `_applyKeepingEdits`. That merges the returned ticket with the unsaved property form the way live updates do. A field the send itself changed (the status after sending) takes the server's value, and the other unsaved edits stay unsaved. Test: `a sent reply keeps unsaved properties and follows a new contact`.

### Calls lose the matched customer

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/helpdesk/call_dialogs.dart:148-150`
- Status: fixed (ec3d608)

When the number matches a customer's main number, the row's "Log call" button calls `_log()` without that customer (`call_dialogs.dart:142-151`), and `CallDialog` starts with `_customer` null and sends it as `customerId` (`:194`, `:227`). The incoming-call page also lists customer matches with no way to select one (`incoming_call_page.dart:253-261`, `:123-131`). The server does not recover the customer: with no `contact_id` it looks up contacts by phone only (`crates/helpdesk/src/tickets.rs:1626-1639`) and otherwise uses the submitted `customer_id` (`:1679-1682`). The call is logged without a customer unless the agent picks it again by hand.

Resolution: `showCallDialog`/`CallDialog` take the matched `CustomerMatch` and preselect it as a removable chip. The lookup dialog's customer rows pass it, and the incoming-call page has a "Log call" button per customer match. Tests in `app/test/incoming_call_test.dart`.

### Calls can link to the wrong contact

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/helpdesk/call_dialogs.dart:68-73`
- Status: fixed (ec3d608)

The lookup result is kept when the phone field is edited (`call_dialogs.dart:49-66`), but `_log` reads the number currently in the field (`:68-74`). If the agent edits the number and then picks a contact from the old result, the call is saved with that contact and the new number. With an explicit `contact_id` the server takes the contact as given and does not compare it with the number (`crates/helpdesk/src/tickets.rs:1626-1628`). The call form shows the contact name and the number before saving (`call_dialogs.dart:251`, `:288`), so impact is low.

Resolution: Editing the number in the lookup dialog drops the previous matches, so a contact can only be picked from a lookup of the number that will be logged. Test: `the caller lookup keeps the matched customer for the call`.

### Older invoice dates break the picker

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/finance/invoice_form.dart:61-63`
- Status: fixed (ec3d608)

`InvoiceDateField` passes the stored date as `initialDate`, and the default range is January 1 five years back to five years ahead (`invoice_form.dart:57-64`). The supplier invoice screen does not pass a range (`invoice_screen.dart:413-428`). For a draft dated outside that range (rare: older than about five years, or a due date far in the future), `showDatePicker` fails its `initialDate` range assertion. Clamping the initial date, or widening the range to include the value, fixes it. Impact is low.

Resolution: `InvoiceDateField` widens the range to include the stored date and clamps the initial date into the range, so the picker's assertion cannot fail. Test: `app/test/invoice_date_field_test.dart`.

### Saved rebates appear to fail

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/finance/customer_rebates_page.dart:97-99`
- Status: fixed (ec3d608)

The save and the reload of the list run in one `_run` (`customer_rebates_page.dart:90-99`). If the POST/PUT succeeds and the GET fails, the page shows the error and the old list (`:48-59`, `:187-195`). Retry only reloads (`:192`), but a user who thinks the save failed may create the schedule again with a second POST. Impact is low.

Resolution: When the POST/PUT worked but the reload failed, the page now says "Saved. The list could not be refreshed: ..." rather than showing the bare error. No widget test (the page has no test setup).

### Readers cannot filter to their language

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/kb/kb_page.dart:155-158`
- Status: fixed (ec3d608)

The `null` option is labelled with the UI locale's language, and that language is left out of the real options (`kb_page.dart:149-158`). The server does not use the UI locale for `null`: it falls back to the company's default language (`crates/kb/src/staff.rs:37-44`, `:386-387`). When the user's UI language differs from the company default, the option named for their language actually shows the company language, and their own language cannot be selected.

Resolution: The empty choice, labelled with the UI language, now asks the server for the UI language explicitly, so the label matches what is shown and the user's own language is the default. The server still falls back to the company language per article (shown with the language chip). Test: the staff list test in `app/test/kb_test.dart` checks the first request asks for `en`.

### Invalid monthly dates become day one

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/reports/report_schedules_page.dart:386-388`
- Status: fixed (ec3d608)

An empty or non-numeric day of month becomes `1` (`report_schedules_page.dart:386-388`), and the server accepts 1 as a valid day (`crates/reports/src/schedule_routes.rs:204-215`). Out-of-range numbers such as 31 are rejected by the server and the error is shown. Clearing the field or mistyping it, though, silently moves an existing schedule to the first of the month.

Resolution: A monthly schedule with an empty, non-numeric or out-of-range day is refused in the dialog with a message, rather than being sent as day 1. Test: `an empty day of the month is refused, not sent as the 1st` in `app/test/report_schedules_test.dart`.

### Old requests advance another tutorial

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/tutorial/api_events.dart:16-18`
- Status: fixed (ec3d608)

`tutorialSessionId` records only whether a token is present, not which user it belongs to (`api_events.dart:16-18`), while tutorial progress is stored per token subject (`controller.dart:83-90`). The gap is real but very narrow, so informational is closer than remediation_recommended. On a user switch the controller rebuilds and restored progress comes back paused (`controller.dart:300-335`). `_onEvent` ignores events while not running (`:531-538`). The second user would have to resume a matching step before the first user's request finishes.

Resolution: `tutorialSessionId` now includes the token's subject (or, for a token that is not a JWT, the token's hash code) rather than only the fact that there is a token. `tokenSubject` moved from `controller.dart` to `api_events.dart` with it. Test: `a token session is scoped by the token subject and the company` in `app/test/tutorial_engine_test.dart`.

### To-do badge stays stale after adding an item

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/todo/todo_repository.dart:48-49`
- Status: fixed (ec3d608)

`add` calls `todoCreate` directly instead of through `_changed` (`todo_repository.dart:23-27`, `:40-60`), so `todoMutationProvider` is not bumped. After a quick-add, `refreshTodoLists` invalidates only the item lists (`todo_quick_add.dart:16-20`, `:67`), not `todoCountsProvider`. `showTodoQuickAdd` is the only caller of `add`. The nav badge (`todo_badge.dart:14-20`) then waits for the periodic or resume refresh (`todo_repository.dart:172-178`).

Resolution: `TodoRepository.add` goes through `_changed`, so `todoMutationProvider` is bumped and the badge refreshes. Test: `adding an item tells the badge to refresh` in `app/test/todo_test.dart`.

### Dialogs crash if closed during a failed save

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/helpdesk/tickets_page.dart:412-414`
- Status: fixed (ec3d608)

The `catch` blocks call `setState` without a `mounted` check in the create-ticket dialog (`tickets_page.dart:412-414`), `AnswerEditor._save` (`answers_page.dart:190-192`), the team editor (`helpdesk_settings_page.dart:315-317`) and the KB category editor (`kb_categories_page.dart:122-137`). The same applies to `_pick` → `_reload` in `reports_page.dart:52-62`. The dialogs can be closed with Cancel or by tapping the barrier while a request runs. This produces a logged `setState() after dispose` error, not a user-visible crash, so informational would fit. The calendar case (`calendar_page.dart:322-333`) only writes to a controller that is never disposed (see the controller finding) and does not throw.

Resolution: The create-ticket dialog, `AnswerEditor`, the team editor and the KB category editor check `mounted` before `setState` in their catch blocks. The helpdesk reports page returns after the date picker if it is gone. The holiday card's picker callback checks `mounted` too, now that its controllers are disposed.

### Create-ticket button can submit duplicates

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/helpdesk/tickets_page.dart:558`
- Status: fixed (ec3d608)

The Create button is always enabled (`tickets_page.dart:558`), and `_save` has no busy guard (`:393-415`). `NewTicketInput` has no client or request id the server could use to drop repeats (`crates/helpdesk/src/tickets.rs:233-251`). Repeated taps while the request runs create duplicate tickets.

Resolution: `_save` keeps a `_saving` flag set before the request, and Create is disabled while it is set (enabled again after a refusal). Test: `app/test/new_ticket_dialog_test.dart`.

### Editor dialogs leak their text controllers

- Level: informational · Reliability
- Location: `app/lib/features/helpdesk/automation_page.dart:459-470`
- Status: fixed (ec3d608)

`_rebuildTexts` clears the controller maps and creates new controllers without disposing the old ones (`automation_page.dart:459-470`). `_RuleEditorState` (`:418`), `_AnswerEditorState` (`answers_page.dart:114`), `_HoursCardState` and `_HolidaysCardState` (`calendar_page.dart:139`, `:318`) define no `dispose`. These controllers are only referenced by their own state, so the garbage collector reclaims them. This is hygiene, not a growing leak.

Resolution: `_RuleEditorState` disposes its controllers, and `_rebuildTexts` disposes the replaced action controllers after the frame. `_AnswerEditorState` (with its tab controller), `_HoursCardState` and `_HolidaysCardState` now have `dispose`.

### Internal notes carry into public replies

- Level: action_required · Security
- Location: `app/lib/features/helpdesk/ticket_screen.dart:1415-1417`
- Status: dismissed (one visible draft; nothing hidden is sent)

The composer has one draft for both modes by design: switching changes `_replyChosen` (`ticket_screen.dart:1415-1417`), and the body and attachment list stay on screen in the same editor and `AttachmentComposer` (`:1474-1501`). Switching visibly changes the editor from the amber "Internal note" field to "Message", shows the To/Cc/Subject row, and relabels the button "Send" (`:1449-1487`, `:1552-1558`). No note text or attachment the agent cannot see goes into the reply. The server sends exactly the submitted body and attachment ids (`crates/helpdesk/src/tickets.rs:1206-1216`, `:1295`, `:1303`), and those are the visible ones. Separate drafts per mode could be a UX improvement, but this is not a disclosure path.

### Billing submits invalid quantities

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/finance/customer_billing_page.dart:400-404`
- Status: dismissed (server rejects non-numeric and non-positive quantities)

The client check is loose (`customer_billing_page.dart:398-404`), but the server deserializes `quantity` as `Decimal` (`crates/finance/src/billing.rs:107-110`), so non-numeric or non-finite text is rejected as a request error. `validate_quantity` rejects zero, negative and over-precise values for both invoice and credit lines (`billing.rs:260-268`, `:558`, `:832`). The dialog shows the error (`customer_billing_page.dart:429-430`).

### Custom schedules can omit their report

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/reports/report_schedules_page.dart:370-373`
- Status: dismissed (server returns 422 "a custom schedule needs report_id")

The dialog does not check `_reportId`, but the server rejects a custom schedule without one (`crates/reports/src/schedule_routes.rs:274-277`). The dialog's `catch` shows that message (`report_schedules_page.dart:408-413`). No schedule without a report can be stored.
