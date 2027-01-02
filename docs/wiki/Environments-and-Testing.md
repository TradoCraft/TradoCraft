# Environments and testing

**Purpose.** Try an import, an upgrade or a new document layout on a copy of the customer's data, without any risk of mailing real customers or touching live data. Also set up the tutorial environment for training.

## Concepts

An environment is one database served by one API instance ([ADR 0043](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0043-environments.md), [ADR 0048](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0048-environment-clones-and-outbound-safety.md)).

| Kind | Use |
|---|---|
| `live` | the real data (default) |
| `test` | a clone of live to try things on |
| `tutorial` | a clean database with demo data for the story-mission tutorial |

- The kind is set at start with `APP_ENV_KIND` (`live`, `test` or `tutorial`). Any other value stops the API at start. `APP_ENV_NAME` is the display name (default: the name of the database; for a live environment the word `live`).
- `GET /api/v1/meta/environment` returns the name, kind, database name and version. It needs no sign-in. For a live environment the database name and the version are empty.
- **Banner.** A strip at the top of the app shows `TEST · <name>` (yellow) or `TUTORIAL · <name>` (green). A live environment has no strip. In the app's list of environments every environment has a label with its kind; live is blue there. When you add an environment in the app, its kind comes from the server.
- **Outbound side effects are switched off for every kind except `live`.** Mail is forced to files (`.eml` files, never sent over SMTP) whatever `MAIL_TRANSPORT` and `SMTP_*` say, and the worker does not poll the mailbox, even when `IMAP_HOST` is set. Both programs log a warning that starts with `OUTBOUND SAFETY:`. Only a dedicated test mailbox may be polled, with `ALLOW_INBOUND_MAIL_IN_NON_LIVE=1`.
- **Also off outside `live`:** the EU VAT lookup, the sync with Microsoft 365 and Google calendars, sending electronic invoices, and making payment files for the bank. Two of these can be switched on for a trial: electronic invoices to a test account with `ALLOW_EINVOICES_IN_NON_LIVE=1`, and payment files with `ALLOW_PAYMENT_FILES_IN_NON_LIVE=1` ([[Configuration-Reference]]).
- The packaged Compose file runs with `APP_ENV_KIND=tutorial`: that is why it never sends real mail.

## Prerequisites

- A shell on the host that runs PostgreSQL's clients: `psql`, `pg_dump`, `pg_restore`, `curl` and `jq`. Docker is not needed.
- A built `tradocraft-api` (and `tradocraft-worker` if you want the worker). Without built programs `envctl` uses `cargo run`. Set `ENVCTL_API_BIN` and `ENVCTL_WORKER_BIN` to use programs from elsewhere.
- `DATABASE_URL` in the environment or in `.env`, for a user that may create and drop databases: `DATABASE_URL=postgresql://user:pass@host:5432/tradocraft`.
- `FILE_STORAGE_DIR` pointing at the live file storage (default `data/files`), because a clone copies the files that its records refer to. A missing file stops the clone with `referenced source payload unavailable`.
- Each instance binds to loopback (`ENVCTL_BIND_HOST`, default `127.0.0.1`) on a free port from `ENVCTL_PORT_MIN` to `ENVCTL_PORT_MAX` (8100 to 8199). The instance files are under `ENVCTL_DIR` (default `~/.local/share/tradocraft-envs`).

## Protect the live database

Register it once so `envctl drop` refuses it:

```bash
scripts/envctl register live_main --database tradocraft --kind live
```

`envctl` never creates or starts a live environment, and only drops environments it created itself, on the server it created them on, and never a database that another entry also names (for example a copy you later registered as live). A clone of a registered environment must come from the server that environment was registered for. The names `live`, `postgres`, `template0`, `template1`, `default` and `all` are reserved.

## Clone live into a test environment

```bash
scripts/envctl clone tradocraft trial1 --kind test             # copy, scrub, start the API
scripts/envctl clone tradocraft trial2 --anonymize --worker    # also anonymize; run the worker
scripts/envctl list; scripts/envctl status; scripts/envctl versions
scripts/envctl stop trial1 && scripts/envctl start trial1 --worker
```

The command prints the URL, for example `http://127.0.0.1:8100`. In the app add an environment with that address; the kind and name show in the banner.

A clone is made with `pg_dump | pg_restore` in a read-only session, so live can stay in use while it is copied. The new instance migrates the clone at start, so you can test an upgrade by running a newer build against a clone ([[Upgrading-and-Verifying-Releases]]). A clone is a snapshot and never syncs; make a new one for fresh data.

What a clone changes:

- Always: portal login links, portal sessions and satisfaction survey links are deleted; identity-provider bindings are cleared (the first sign-in binds by e-mail again); queued mail is cancelled; the worker heartbeat tables are emptied. Access keys of service accounts and calendar feed links are revoked, so make new ones for the test environment. Helpdesk mailboxes and the calendar connections are switched off. The connection to Peppol is deleted, and invoices that were being sent are closed. Mail is written to `ENVCTL_DIR/envs/<name>/outbox/*.eml`. The API and worker of a clone never get the shell's `SMTP_*` and `IMAP_*` variables.
- With `--anonymize`: e-mail addresses and phone numbers of customers, suppliers, the company, contacts, tickets and queued mail are replaced; raw e-mails and mail attachments are dropped; users who are not an admin are replaced. Admins keep their address so sign-in works. Bank statements, and the journal entries booked for them, lose the name, account number, message and bank reference of whoever paid or was paid. The files of earlier ledger exports are emptied, because they repeat it. Supplier bank accounts become fake ones and payment files are emptied. Titles, descriptions, places and links of meetings and the addresses of their guests are replaced, and so are the notes of recalls.
- **Not scrubbed, even with `--anonymize`:** names, postal addresses, VAT numbers, the company's own IBANs, free text, ticket subjects and bodies, audit data and product and price data. Do not give an anonymized clone to people who may not see that data.

## Sign in to a clone

- With `AUTH_MODE=dev` (the default of `envctl`) use any copied user; there is no password. With `--anonymize` other users become `user-<hash>@example.test`.
- With OIDC the clone needs the same `OIDC_ISSUER` and `OIDC_AUDIENCE` as live ([[Sign-in-and-MFA]]).
- Instances listen on loopback only. To reach one from other machines, put a reverse proxy in front only if the clone uses OIDC, or the proxy itself authenticates users, restricts who may connect and strips any `X-Dev-User` header. Dev authentication refuses non-loopback binds, because every caller could then choose any identity.

## Tutorial environment

`scripts/tutorial-env` wraps `envctl` to give a clean environment of kind `tutorial` with the demo company, for training with the story-mission tutorial:

```bash
scripts/tutorial-env up       # create (first time), start, print the address and the steps
# in the app: login page > Environments > add the printed address; sign in as
# admin@example.com; account menu > Tutorial > Start chapter 0
scripts/tutorial-env update   # git pull --ff-only, rebuild the API, restart
scripts/tutorial-env reset    # replay from chapter 0 (drops and recreates; asks first, --yes skips)
scripts/tutorial-env down     # stop the instance, keep the data
scripts/tutorial-env status
scripts/tutorial-env address  # only the URL
```

`--name NAME` replaces the default name `tutorial`. `reset` refuses any environment that is not registered as `tutorial` or `test`. The demo users (for example `admin@example.com`) need `AUTH_MODE=dev`, which is the default of `envctl`. Set `TYPST_BIN` if `typst` is not on `PATH`: several chapters create PDFs, such as the quotation. The tutorial records start with `TUT-` and never mix with real data because the database is separate.

You can also create an empty environment with `scripts/envctl create-empty practice --kind tutorial --seed` (the seed needs `AUTH_MODE=dev`).

## Drop an environment

```bash
scripts/envctl drop trial1          # asks you to type the name; --yes skips the question
```

It stops the instance, drops the database and removes `ENVCTL_DIR/envs/<name>`.

## Verify

1. `scripts/envctl status` shows the instance running with its URL, and `scripts/envctl versions` its migration and app version.
2. In the app the banner shows the kind and name.
3. Cause something that sends mail (a ticket reply or a portal login link request): a `.eml` file appears in `ENVCTL_DIR/envs/<name>/outbox/` and nothing reaches a real mailbox.
4. The instance's log (`ENVCTL_DIR/envs/<name>/api.log`) contains `OUTBOUND SAFETY:`.

## Common problems

| Symptom | Cause and fix |
|---|---|
| `DATABASE_URL is required` | Set it in the environment, in `.env`, or with `--database-url` (without a password: it would show in the process list and shell history; use `~/.pgpass` or `PGPASSWORD`). |
| `migration ... is not in this checkout, so its data would not be anonymized` | The program is newer than the `envctl` scripts. Use `envctl` from the same version as the program. |
| `no built tradocraft-api binary and no cargo` | Build the programs or set `ENVCTL_API_BIN`. |
| `referenced source payload unavailable` | `FILE_STORAGE_DIR` does not point at the live file storage on this host, or the files there still have the folders of 0.8.0 or older. See "Moving the uploaded files" in [[Upgrading-and-Verifying-Releases]]. |
| The clone does not start in time | A big database or a slow build: raise `ENVCTL_START_TIMEOUT` (default 180 seconds). |
| `drop` refuses | The environment is registered as live, was not created by `envctl`, another registered entry names the same database, or `DATABASE_URL` points to another server than the one it was created on. |
| No mail arrives from a test environment | Intended: look in the `outbox` folder. |
| A clone of an older database shows the amber worker strip | The clone's worker is not running; start it with `--worker`. |

Related: [[Importing-Data]] (rehearse the cutover here), [[Backup-and-Restore]] (the restore drill uses a clone), [[Troubleshooting]], [[Integrator-Guide]]. Technical details: [runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/test-environments.md).
