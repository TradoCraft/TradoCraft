# Audit trail and worker health

**Purpose:** find out who changed what, notice when the background worker has stopped, and understand
the message people see when two of them edit the same record.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Read the audit trail | `audit.view` | admin only |
| See the worker warning strip | `users.admin` | admin |
| Meet a concurrent-edit message | anyone who edits | - |

`audit.view` is deliberately not a `.read` permission: the read-only Viewer role must not see the trail,
which can hold values a role may not read on the record itself. No company can switch the audit trail off
(it belongs to no module). To give a non-administrator access, see [[Users-Roles-and-Modules]]; roles
are fixed, so that means making them an administrator.

## Audit trail

**Where:** web app, **Admin**, then **Audit trail** (`/app/admin/audit`). Flutter: Administration, tab
**Audit trail**.

1. Optionally narrow the list with the filters: **Record type** (only kinds that have events), **Action**
   (type the whole action name, for example `updated`, and press **Apply** in the web app or Enter in the Flutter app), **From** and **Until**
   (whole days, both included). **Clear dates** removes the date filters.
2. Events are listed newest first, 50 at a time. **Load older events** fetches the next page.
3. Each event shows who did it, when, the record type and record id, the action, and the details.

**Who** is the person's name, else their e-mail address, else **System** (a customer acting in the portal,
or a background job; the details then say who acted). **Details** read `field: old -> new` for changed
fields, then other recorded values as written, or "No details were recorded.".

### What is recorded

Every business change is written in the same transaction as the change itself, so a change and its
record always exist together. What an event holds depends on the module that wrote it:

- Customers, suppliers, orders and quotations record the changed fields with old and new values. Many
  other changes record only the action and an identifier (for example `created`, `status_changed`).
- Role and module changes of users, helpdesk rules and settings, price corrections, mail
  setting changes and identity provider changes are recorded. Identity provider changes belong to the
  company of the administrator who made them.
- **Sign out** and **Sign out everywhere** are recorded (`sign_out`, `sign_out_everywhere`, record type `user`).
- Changes made with an access key carry the name of the service account ([[Users-Roles-and-Modules]]).
- The worker records some events itself as **System** (for example a report schedule run, SLA notices).
- Reading the trail is not itself recorded.

### What is not available

- There is no filter by person in the screen, no export and no automatic deletion of old events; the
  trail grows and is part of your backups ([[Backup-and-Restore]]).
- The trail covers the active company only.
- **Per-record history:** in the Flutter app the customer form and supplier screen have a **History**
  button (visible with `audit.view`) that shows that record's events. The web app has the company-wide
  trail only; filter by Record type to narrow it.

Background: [ADR 0059](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0059-audit-trail-viewer.md).

## Worker health

A background program, the **worker**, fetches and sends e-mail, escalates SLA breaches, generates
maintenance visits, plans stock counts, runs large imports and planning runs, keeps calendars in step, sends
reminders, electronic invoices and scheduled report mail, and more. When it stops, mail piles up silently, so the
application watches it.

**What you see:** while you are signed in as an administrator, an amber strip appears under the
environment banner. The web app says:

- "Background worker has been unreachable since *time* - outbound and inbound e-mail are paused."
- "No background worker heartbeat has been recorded yet - outbound and inbound e-mail are paused."
  (a fresh installation without a worker, or one that never started).

The Flutter app says the same in other words: "The background worker has not run since *time*: e-mail is not
sent or fetched and SLA breaches are not escalated.", or "No background worker has run yet: ...".

The app asks every minute. People without `users.admin` never see it. A failed check is not shown as
"down"; the strip only appears when the server says so.

**How it works:** the worker writes a heartbeat at the start of every pass (every 30 seconds by default).
It counts as down when the last beat is older than three passes plus one minute (150 seconds by default).
When a late worker comes back, the gap is stored as an **outage** and one system e-mail goes to every active
administrator of each company, naming the period (in UTC) and what did not happen (mail, SLA escalation,
maintenance visits). That mail can only go out after the worker is running again, which is why the strip
warns you during the outage. Several workers may run at once; the heartbeat only says at least one is alive.

There is no screen that lists past outages; the outage mail and the stored outage record serve the
integrator's operations work. **Not documented yet:** a view of past outages in the app.

**What to do:** tell the integrator ([[Troubleshooting]]). Queued mail stays in the outbox and is sent when the
worker returns. In a test or tutorial environment mail is written to files and never sent
([[Environments-and-Testing]]). Background:
[ADR 0052](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0052-worker-heartbeat.md).

## Concurrent-edit conflicts

When two people open the same record and both save, the second would normally overwrite the first. To
prevent that, customers, quotations, orders, helpdesk tickets, opportunities, contacts, products and
suppliers carry a version number, and the app sends the version it showed when you saved.

**What you see:**

- The server refuses the save with a conflict (`record_changed`) and a message such as
  "customer C-100 was changed by someone else; reload it before saving". Nothing was written.
- In the Flutter app, an open customer, quotation, order or ticket also shows a banner as soon as someone
  else saves: "Someone else saved changes to this record. Reload to see their changes before saving
  again." Your unsaved edits are kept on screen; press **Reload**, look at their changes, and apply yours
  again. On tickets, the colleague's change is merged with your unsaved form where possible.
- Delivery notes use an older check of their own and answer with the code `delivery_note_changed`.

**For the administrator:** this is not a fault. There is no record lock to clear and nobody to "kick out";
the version check happens where the write happens. Imports, scripts and the configurator's re-import send
no version on purpose and overwrite. If a person says "my save was refused", ask them to reload; if it keeps
happening on a record nobody else touches, check the audit trail for a script or import writing to it.
Background: [ADR 0073](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0073-concurrent-edit-protection.md).

## Common problems

- **The amber strip never goes away.** The worker is not running or cannot reach the database; contact the
  integrator.
- **I cannot find an old change.** Events are never deleted, but only some modules record field values;
  filter by Record type and Action, and use **Load older events**.
- **The audit trail tab is missing.** You do not have `audit.view`.
- **E-mail and scheduled reports stopped together.** Look at the worker strip first.
