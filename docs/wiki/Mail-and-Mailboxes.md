# Mail and mailboxes

**Purpose.** Make TradoCraft send mail (ticket replies, portal login links, scheduled reports, to-do digests) and receive helpdesk e-mail as tickets.

Deeper material: [helpdesk-mailboxes runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/helpdesk-mailboxes.md), [ADR 0054](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0054-helpdesk-mailboxes.md), [ADR 0048](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0048-environment-clones-and-outbound-safety.md).

## How it works

- The API only **queues** mail in an outbox. The **worker** sends it and fetches incoming mail, so the worker must run. The app warns administrators when it does not.
- A company can have several helpdesk mailboxes (Helpdesk > Settings > Mailboxes, permission `helpdesk.admin`). Each is **Microsoft 365 (Exchange Online)** with an application registration and client secret, or **IMAP and SMTP** with user name and password.
- The password or client secret is **never entered in the app**. It is an environment variable of the worker: `MAILBOX_SECRET_<NAME>`, where `<NAME>` is the "name of the secret" you type in the app (upper-case letters, digits, underscores).
- One mailbox is the default: system mail (portal login links, SLA notices) and replies to tickets without a mailbox leave through it.
- Meeting invitations carry a calendar file and name the company's sending address as the organizer's address, so calendar programs send their accept and decline answers there. The helpdesk recognises such answers, records them on the meeting and makes no ticket ([[Calendar]]). Answers are only recorded when the worker fetches the mail of that address:
  - With an active default mailbox, its address is named. Its incoming mail must be fetched ("Fetch incoming e-mail" on): a default mailbox that only sends leaves the answers unread.
  - Without one, the company's e-mail address (company settings) is named. The answers are read when the worker's `IMAP_*` account receives the mail of that address, and are not read otherwise.
  - Without either, the company has no address to send from: invitations, like every other system mail, are not sent.
- A company without mailboxes keeps using the worker's `MAIL_TRANSPORT`, `SMTP_*` and `IMAP_*` variables.

## Option A: one SMTP server by variables

Prerequisites: an SMTP account. Steps:

1. Set on the worker:

   ```bash
   MAIL_TRANSPORT=smtp
   SMTP_HOST=smtp.example.com
   SMTP_PORT=587
   SMTP_USER=...
   SMTP_PASSWORD=...
   SMTP_SECURITY=starttls     # starttls | tls | none (none with a login: only localhost)
   ```

2. Optional, incoming mail from one mailbox: `IMAP_HOST`, `IMAP_PORT` (993), `IMAP_USER`, `IMAP_PASSWORD`, `IMAP_MAILBOX` (`INBOX`), `IMAP_TLS` (`false` only for localhost). Set `HELPDESK_COMPANY_ID` if the database does not hold exactly one company.
3. Restart the worker.

`MAIL_TRANSPORT` defaults to `files`: mail is written as `.eml` files to `MAIL_FILES_DIR` (default `outbox`) and nothing is sent. Any other value than `smtp` or `files` stops the worker.

## Option B: Microsoft 365 mailbox

1. **Register an application** in the Entra admin centre (single tenant, no redirect URI). Note the tenant ID and application (client) ID.
2. **Permissions:** Microsoft Graph, *Application permissions*, `Mail.ReadWrite` and `Mail.Send`, then grant admin consent. Delegated permissions do not work: the worker signs in without a user.
3. **Restrict the application to the helpdesk mailboxes.** The permissions of step 2 alone allow every mailbox of the tenant. Choose one way, not both:
   - *RBAC for Applications* (recommended by Microsoft): remove `Mail.ReadWrite` and `Mail.Send` and their consent from the registration, and give the application the Exchange roles *Application Mail.ReadWrite* and *Application Mail.Send* scoped to a management scope that holds only the helpdesk mailboxes (`New-ServicePrincipal`, `New-ManagementScope`, `New-ManagementRoleAssignment`).
   - *Application access policy* (older): keep the permissions and limit them with a mail-enabled security group:

     ```powershell
     New-ApplicationAccessPolicy -AppId <client id> -PolicyScopeGroupId helpdesk-mailboxes@contoso.com `
       -AccessRight RestrictAccess -Description "tradocraft helpdesk"
     Test-ApplicationAccessPolicy -Identity support@contoso.com -AppId <client id>      # Granted
     Test-ApplicationAccessPolicy -Identity someone.else@contoso.com -AppId <client id> # Denied
     ```

     A change can take up to an hour.
   - Verify the scope with a Graph token (client credentials): reading `support@...` works; reading or sending as a mailbox outside the scope must fail with HTTP 403.
4. **Create a client secret** (Certificates & secrets). Copy the *Value*, not the Secret ID. Note the expiry: when it expires, fetching and sending stop.
5. **Give the secret to the worker**, bound to the company:

   ```yaml
   worker:
     environment:
       MAILBOX_SECRET_SUPPORT: "the client secret value"
       MAILBOX_BIND_SUPPORT: "<company id>"
   ```

   Restart the worker. One application can serve several mailboxes: use the same secret name.
6. **Add the mailbox in the app:** connection *Microsoft 365 (Exchange Online)*, the mailbox address (a shared mailbox works), tenant ID, application ID, name of the secret (`SUPPORT`), the team new tickets start in. Mark one mailbox as default.

## Option C: IMAP/SMTP mailbox (Exchange Server on-premises, other servers)

1. Make sure IMAP is enabled on the server (on Exchange Server IMAP4 is off by default) and that SMTP submission accepts authenticated clients (587 STARTTLS).
2. Give the worker the password and bind it to the company **and the servers it may be sent to**:

   ```bash
   MAILBOX_SECRET_SUPPORT=...
   MAILBOX_BIND_SUPPORT=<company id>:imap.example.com,smtp.example.com
   ```

   The worker never sends a password to a server that is not listed. Restart the worker.
3. Add the mailbox in the app: connection *IMAP and SMTP*, user name, IMAP server (993 with TLS by default; IMAP without TLS only for a server on the same machine), folder (`INBOX`), SMTP server, port and encryption (587 STARTTLS, 465 TLS), name of the secret. Switch "Fetch incoming e-mail" off for an address that only sends.

Exchange Online refuses password sign-in: use Option B for it.

## Verify

- Within one worker pass (`POLL_SECONDS`, 30 s by default) the mailbox shows "E-mail last fetched on ...", or the reason it failed.
- Send an e-mail to the mailbox: it becomes a ticket in the mailbox's team (else the default team). Reply from the ticket: it leaves from the same mailbox.
- Request a portal login link: it arrives from the default mailbox.
- **Microsoft 365 one-time check.** The Graph connection is tested in code against a stand-in, not against Microsoft, so run this once per mailbox, as the worker:

  ```bash
  docker compose exec worker tradocraft-worker check-mailbox "Support"
  ```

  `Support` is the mailbox's name in the app. Pause inbound polling for that mailbox in the app first and wait one poll interval: otherwise a poll can turn the test message into a ticket, which deleting the mail does not undo. The command sends one message to the mailbox itself, prints `ok` or `FAIL` for each step, moves the message to Deleted Items, and exits non-zero when a step fails. It refuses to run outside a live environment, for an IMAP/SMTP mailbox, and when two companies have an active mailbox of that name. Read the `Message-ID` verdict (`kept`, `replaced when the draft is made...`, or `WARNING: changed when the message is sent`) as explained in the runbook. Also reply once with an attachment and check it arrives and sits in Sent Items.

## Other connections with the same kind of secret

Company calendar connections to Microsoft 365 and Google use the same `MAILBOX_SECRET_<NAME>` and `MAILBOX_BIND_<NAME>` variables on the worker; the steps are in [[Calendar]]. Electronic invoicing has variables of its own, `EINVOICE_SECRET_<NAME>` and `EINVOICE_BIND_<NAME>`; see the [Peppol runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/peppol-sending.md).

## What the mailbox line means

| Shown | Do |
|---|---|
| No e-mail fetched yet | the worker is not running, or this is not a live environment |
| the worker has no `MAILBOX_SECRET_X` variable, or `MAILBOX_BIND_X` does not allow this company and server | set both on the worker, restart it |
| signing in to Microsoft 365: HTTP 401 ... Invalid client secret | wrong or expired secret: create a new one, update the variable |
| HTTP 400 ... tenant ... not found | wrong tenant ID in the app |
| listing unread mail: HTTP 403 | permissions, admin consent or the access scope are wrong (steps 2 and 3) |
| listing unread mail: HTTP 404 | the address is not a mailbox of this tenant |
| HTTP 429 (retry after N s) | Microsoft throttles the application: wait |
| an e-mail is larger than 35 MB and was left unread | handle it by hand in the mailbox |
| an e-mail could not be turned into a ticket (see the worker log) | the message stays unread; the worker log gives the reason. Handle it by hand if it does not go away |
| an e-mail could not be downloaded (...) | the same: the message stays unread and the other mail is still fetched |
| IMAP login / connecting to IMAP server | wrong user, password, server or port, or IMAP is off |

A reply that could not be sent shows its reason on the message in the ticket and is tried five times. It is never sent through another mailbox than its own. If the Microsoft 365 message says it was not sure whether an e-mail was sent, look in the mailbox's Sent Items before sending it again.

## Test and tutorial environments

Outside `APP_ENV_KIND=live` the worker writes mail to files and fetches nothing, whatever the transport settings say. `scripts/envctl clone` also switches every mailbox off in the clone. To try inbound mail in a test environment use a **dedicated test mailbox**: change the address in the clone, switch the mailbox on, give the clone's worker the secret and `ALLOW_INBOUND_MAIL_IN_NON_LIVE=1`. Fetching marks mail as read there. Sending stays off in every non-live environment. See [[Environments-and-Testing]]. The packaged Docker setup is `tutorial` and writes mail to the `outbox` volume (`/app/outbox` in the worker).

## Common problems

- Nothing is sent and `.eml` files appear: `MAIL_TRANSPORT` is `files` (the default) or the environment is not `live`.
- Worker exits at start: `MAIL_TRANSPORT=smtp` without `SMTP_HOST`, or `IMAP_HOST` set without `IMAP_USER` and `IMAP_PASSWORD`, or `HELPDESK_COMPANY_ID` missing with several companies.
- A removed or switched-off mailbox: replies of its tickets go out from the default mailbox; removing a mailbox keeps its tickets. The same e-mail sent to two helpdesk addresses becomes one ticket.

More: [[Troubleshooting]], [[Helpdesk-Setup]], [[Configuration-Reference]].
