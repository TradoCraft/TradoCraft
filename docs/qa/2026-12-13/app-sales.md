# Qodo review: app sales features

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `app/lib/features/{quotations,orders,customers,contacts,opportunities,price_lists,products,configurator,shipping}`
- Mode: `--full --deep`
- Reviewed as a partial tree: Qodo saw only these feature folders, not `app/lib/shared`, `app/lib/framework`, the generated client in `app/lib/api` or the server (`apps/api`, `crates/*`). Each finding below was checked against the full tree at the reviewed commit.

## Findings

### Quotes omit late configuration edits

- Level: action_required · Correctness
- Location: `app/lib/features/configurator/runner_state.dart:736-739`
- Status: open

All three parts hold. Nothing in the runner or the builder locks input while `busy` is set. The only guards are on buttons (`runner_screen.dart:354-364`, `builder/revision_editor.dart:297-318`). In the runner, `quote()` saves at most twice and then calls `quoteConfiguration` without checking `dirty` again (`runner_state.dart:736-745`). The server quotes the stored inputs (`crates/configurator/src/routes.rs:1120-1127`), so an edit made during the second save is left out of the quotation. In the builder, `activate()` checks only `errors` after its save (`builder/editor_state.dart:270-273`). It then calls `_loaded(r, ...)`, which replaces the draft and sets `dirty: false` (`editor_state.dart:155-165, 277`), so an edit made during that save is silently dropped. The most serious part is not a race. "Mark as Sent" is enabled on a draft that has unsaved edits (`quotations/quotation_screen.dart:1023-1033`). `_doSend` sends the stored version by ID (`quotation_screen.dart:746-748`), and `_apply` then clears the unsaved mark (`quotation_screen.dart:528-539`). The quotation goes out without the edits on screen, and nothing warns the user.

### Assembly saves erase late component edits

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/products/bom_tab.dart:268`
- Status: open (BOM tab only)

This holds for the BOM tab. `_saveDraft()` captures the lines and notes up front, and on success it rebuilds `_lines`/`_notes` from the server reply through `_setBom(saved)` (`bom_tab.dart:230-268`, `_setBom` at `bom_tab.dart:195-210`). The tab has no busy lock, so a quantity changed or a line added or removed while `updateBom` is pending is overwritten, and `_activate()` then activates the older snapshot (`bom_tab.dart:323-328`). The quotation and order parts of this finding are guarded. Both screens use `RecordFormView`, which blocks pointer and keyboard input while the form controller is busy (`app/lib/framework/form/record_form_view.dart:283`, `app/lib/shared/live_record_watcher.dart:316-320`). Quotation `_save` and order `_save` both run inside `RecordFormController.run`, which sets `busy` (`app/lib/framework/form/record_form_controller.dart:139-143`).

### Assembly selection jumps back

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/products/bom_tab.dart:213-216`
- Status: open

`_select()` awaits `getBom` and installs whatever comes back. It has no generation check (unlike `_load`, `bom_tab.dart:112-124`), no `mounted` check and no error handling. The revision dropdown stays active at all times (`bom_tab.dart:406`). If the user switches quickly and an earlier response arrives late, it replaces the later choice and resets the editors. A failed request becomes an unhandled exception.

### Assembly activation can target another revision

- Level: remediation_recommended · Correctness (actual impact: informational)
- Location: `app/lib/features/products/bom_tab.dart:324-328`
- Status: open

This is accurate as described. `_saveDraft()` returns `ok` even when the selection changed during `updateBom` (`bom_tab.dart:268-269`), and `_activate()` then reads `_bom!.id` again (`bom_tab.dart:328`). The server limits the damage. A product can have only one draft (`crates/engineering/src/bom.rs:385-393`), and activation refuses anything that is not a draft (`bom.rs:546-550`). The request therefore always fails with "revision N is already active/obsolete": the wrong revision is never activated, but the draft is not activated either and the user sees a confusing error. Severity is overstated.

### Site edits can undo a colleague's work

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/opportunities/baseline_section.dart:641-644`
- Status: open

Both the quick editor and the full item editor send a complete `BaselineItemUpdate` (name, parent, quantity and every value). That payload is built from the item snapshot taken when the dialog opened (`baseline_section.dart:617-645, 818-826`). Unknown attribute keys are copied from that same snapshot (`baseline_logic.dart:64-68`). There is no version precondition anywhere, because the server's `BaselineItemUpdate` has no version field (`crates/crm/src/baseline.rs:269-282`). Concurrent edits therefore overwrite each other without a conflict. A fix needs a server-side version check as well as the client change.

### Opportunity saves can submit twice

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/opportunities/opportunity_form.dart:232`
- Status: open

The Save button is always enabled (`opportunity_form.dart:232`), and `_save()` keeps no pending flag (`opportunity_form.dart:59-103`). A double click while creating sends two `createOpportunity` requests and creates two opportunities. Updates are protected by `expectedVersion`, which makes the second request fail with 409, but creates have no such guard.

### Old pricing error stays when no line is priceable

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/configurator/runner_state.dart:681-684`
- Status: open

This is confirmed. The `inputs.isEmpty` branch resets `pricing` and `pricedPositions` but leaves `pricingError` set (`runner_state.dart:681-684`). The earlier no-customer branch does clear it (`runner_state.dart:645-650`). `LinesPanel` shows `pricingError` in place of the total (`widgets/panels.dart:243-247`), so an old error stays on screen. Impact is cosmetic.

### Serial and rebate dialogs spin forever on load failure

- Level: remediation_recommended · Reliability
- Location: `app/lib/features/products/serials_tab.dart:108-111`
- Status: open

`_reload()` (`serials_tab.dart:118-121`) and `RebatesDialog._load()` (`customers/rebates_dialog.dart:32-38`) have no `try`/`catch`. When a load fails, `_d`/`_rebates` stays null. The dialog then shows its progress indicator indefinitely (`serials_tab.dart:163`, `rebates_dialog.dart:55-56`), with no error message and no retry, and the exception goes unhandled.

### New revision and cancel can hit a closed order screen

- Level: remediation_recommended · Reliability (actual impact: informational)
- Location: `app/lib/features/opportunities/opportunity_form.dart:101`
- Status: open (OpportunityForm part only)

The order-screen part is harmless. `_newRevision` and `_cancelOrder` run inside `RecordFormController.run` (`orders/order_screen.dart:145-151, 291-293, 361-368`). If the screen has been disposed, any exception thrown by `_show` is caught there and dropped, because the controller is disposed with the screen (`order_screen.dart:87-89`; `framework/form/record_form_controller.dart:151-153`). The opportunity part is real but minor. The catch block calls `setState` without checking `mounted` (`opportunity_form.dart:100-102`). If the dialog is closed before a save fails, the result is a "setState() called after dispose()" error that nothing handles.

### Export summaries omit cancelled files

- Level: informational · Correctness
- Location: `app/lib/features/price_lists/price_list_generate.dart:285-286`
- Status: open

This is confirmed. Cancelled files are left out of `written` through `ok` (`price_list_generate.dart:23`), but only entries with an `error` are listed (`price_list_generate.dart:285, 300-307`). A save the user cancelled lowers the count without saying which file was skipped.

### Dialogs and rows leave input controllers undisposed

- Level: informational · Maintainability
- Location: `app/lib/features/opportunities/opportunity_form.dart:35-39`
- Status: open

The examples checked are all accurate. `_OpportunityFormState` has no `dispose()` and owns five controllers (`opportunity_form.dart:36-49`). `_PriceDialogState` in `products/prices_tab.dart:589-592` has none either. `_BomTabState` has no `dispose()` at all, and removing a line drops its `_EditLine` controllers without disposing them (`bom_tab.dart:847`). The order `_ask` dialog creates `subject`/`body` controllers it never disposes (`orders/order_screen.dart:447-450`), and so does the pin dialog in `configurator/widgets/field_widgets.dart:665`. This is a small leak and a lint issue, not a functional bug.

### Renamed tables break existing rules

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/configurator/builder/tables_tab.dart:238`
- Status: dismissed (dangling references are reported on save and block activation)

It is true that a rename does not update the references to the table (`tables_tab.dart:232-238`). Nothing breaks silently, though. Every save returns the server's compile problems with their paths, and the builder shows them (`builder/editor_state.dart:248-261`). The compiler flags an unknown `options_from.table` (`crates/configurator/src/compile.rs:539-545`) and an unknown rule or validation item table (`compile.rs:784-787`). Activation compiles the definition and refuses one with errors (`crates/configurator/src/routes.rs:359`), and only drafts can be edited. Cascading renames would be a convenience feature, not a fix.

### Configuration previews show old inputs

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/configurator/runner_state.dart:544-547`
- Status: dismissed (ordinary debounce window; the server checks again when quoting)

During the 300 ms debounce (`runner_state.dart:475, 544-547`), the previous evaluation stays on screen with `evaluating` false. That happens even when no request is in flight, so an older request arriving inside the window changes nothing in practice, and the timer then starts a fresh evaluation. The claim that a quote can rest on stale validation does not hold. `quote()` saves the current inputs first (`runner_state.dart:737-739`), and the server evaluates the stored inputs again, refusing errors or empty lines (`crates/configurator/src/routes.rs:1127-1144`).

### Assembly saves can persist half a draft

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/products/bom_tab.dart:253-256`
- Status: dismissed (deliberate order; what the screen shows matches the server)

Saving the routing first is documented as deliberate (`bom_tab.dart:249-250`). If the line update then fails, the routing really is stored, so clearing `_routingDirty` is correct. The lines and notes stay on screen as edited, and the next save sends them again. Only drafts can be changed (`crates/engineering/src/bom.rs:503`), and activation never runs after a failed save (`bom_tab.dart:324`). Nothing is lost or misrepresented.

### Queued mailings still offer confirmation

- Level: remediation_recommended · Correctness
- Location: `app/lib/features/customers/mail_merge_page.dart:193-194`
- Status: dismissed (the server's confirm is idempotent per approval)

It is true that the button stays enabled after a successful confirm (`mail_merge_page.dart:185-199, 344-350`). Posting the same approval again is harmless. The server returns 204 without queuing anything if a mailing with that approval ID already exists (`crates/kb/src/mail_merge.rs:404-409`), so no mail is sent twice. At most this is a cosmetic follow-up: clearing `_approvalId` after success.
