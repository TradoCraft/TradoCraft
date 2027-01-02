# Configuration reference

**Purpose.** Every setting the services read from the environment. Source: [.env.example](https://github.com/TradoCraft/TradoCraft/blob/main/.env.example) and the code in `apps/` and `crates/`.

Services: **API** = `tradocraft-api`, **portal** = `tradocraft-portal-api`, **worker** = `tradocraft-worker`. Settings are environment variables; a blank value counts as unset. For `cargo run` load `.env` with `set -a; source .env; set +a`. With Docker Compose put values in the service's `environment:` block. A value in the `.env` file next to the Compose file reaches a service only if that block names it, for example `EINVOICE_SECRET_PEPPOL: ${EINVOICE_SECRET_PEPPOL}`; the worker's block does not name the `MAILBOX_*`, `EINVOICE_*` and `ALLOW_*` settings by itself, and the API's block does not name `CUSTOMER_BILLING_LIVE_COMPANIES`.

"Default" is what the code uses when the variable is unset. `.env.example` sometimes suggests another value for development; that is noted.

## Database and secrets

| Variable | Meaning | Default | Used by | Required |
|---|---|---|---|---|
| `POSTGRES_PASSWORD` | Password of the `tradocraft` role. Read by Docker Compose only (it also builds `DATABASE_URL`). Letters and digits: it is part of a URL. Takes effect only when the `pgdata` volume is first created. | none | Compose, `db` | yes, Compose refuses to start without it |
| `TRADOCRAFT_VERSION` | Image tag to run. Read by the packaged Compose file only ([[Install-with-Docker]]). | the release of that file | Compose | no |
| `DATABASE_URL` | `postgresql://tradocraft:<password>@host/tradocraft` | none | API, worker, portal (fallback) | yes |
| `PORTAL_DATABASE_URL` | Own connection string of the portal server; point it at the portal role (`PORTAL_DB_ROLE`) | `DATABASE_URL` | portal | no, but recommended |
| `PORTAL_DB_ROLE` | Database role the API grants the portal's rights to after its migrations, if the role exists. Create it yourself (`CREATE ROLE ... LOGIN PASSWORD ...`). At most 63 characters: lowercase letters, digits and `_`, starting with a letter or `_`; any other name stops the API at start. | `tradocraft_portal` | API | no |
| `PORTAL_DB_MAX_CONNECTIONS` | Connection pool size of the portal server | 5 | portal | no |

## Sign-in and security

| Variable | Meaning | Default | Used by | Required |
|---|---|---|---|---|
| `AUTH_MODE` | `oidc` or `dev`. Dev trusts the `X-Dev-User` header: local development only. | `oidc` in code; `.env.example` sets `dev` | API | no |
| `ALLOW_INSECURE_DEV_AUTH` | `true` lets dev mode listen on a non-loopback `BIND_ADDR` (a container whose port is published on loopback) | unset | API | no |
| `DEV_DEFAULT_USER` | E-mail used in dev mode when a request names no user | unset | API | no |
| `OIDC_ISSUER` | Issuer of the optional, read-only fallback provider. Set with `OIDC_AUDIENCE` or not at all. | unset | API | no |
| `OIDC_AUDIENCE` | Audience of the fallback provider | unset | API | no |
| `OIDC_CLIENT_ID` | Public client id of the fallback provider, so the sign-in page can use it | unset | API | no |
| `OIDC_SCOPES` | Scopes of the fallback provider | `openid profile email` | API | no |
| `OIDC_MFA_ROLES` | Staff roles that must sign in with MFA, comma-separated, or `*` for all staff; blank leaves it to the provider | blank | API (and the MCP service) | no |
| `OIDC_MFA_ACR` | Exact authentication-context value that proves MFA, instead of `amr` containing `mfa`. Needs `OIDC_MFA_ROLES`. | unset | API (and the MCP service) | no |
| `ALLOW_INSECURE_IDP_URLS` | `true` allows http and internal identity provider URLs; refused when `APP_ENV_KIND=live`, and otherwise refused unless `AUTH_MODE=dev` or `BIND_ADDR` is loopback | unset | API | no |
| `BOOTSTRAP_TOKEN` | Secret for the first-run setup wizard. Required outside dev mode, else the endpoint answers 404. Unset it after setup. | unset | API | for the first run |
| `CORS_ALLOWED_ORIGINS` | Browser origins that may call the API, comma-separated. Unset: localhost on any port with dev mode, none with `oidc`. `*` is refused with dev mode or `APP_ENV_KIND=live`. | unset | API | for web builds on another origin |
| `PORTAL_ALLOWED_ORIGINS` | Browser origins the portal server answers | the origin of every company's `portal_url` | portal | no |

See [[Sign-in-and-MFA]] and [[First-Run-and-Bootstrap]].

## Server and environment

| Variable | Meaning | Default | Used by | Required |
|---|---|---|---|---|
| `BIND_ADDR` | Listen address of the API | `127.0.0.1:8080` (the backend image sets `0.0.0.0:8080`) | API | no |
| `API_PUBLIC_RATE_PER_MINUTE` | Requests per minute per client address on the public, portal, satisfaction-survey, unsubscribe and calendar feed routes; `0`: no limit | `300` | API | no |
| `API_AUTH_RATE_PER_MINUTE` | The same for requesting a portal sign-in link, opening a portal session and the first-company setup; `0`: no limit | `10` | API | no |
| `API_TRUSTED_PROXIES` | Addresses or networks of reverse proxies whose `X-Forwarded-For` is believed, comma-separated | unset (the packaged Compose file sets its `web` container) | API | behind a proxy |
| `API_REQUEST_TIMEOUT_SECONDS` | Longest a request may take, streams excepted; `0`: no limit | `60` | API | no |
| `API_ENABLE_DOCS` | `true` serves the API documentation in a `live` environment; elsewhere it is always on | unset | API | no |
| `APP_ENV_KIND` | `live`, `test` or `tutorial`; any other value stops start-up. Outside `live`, mail is forced to files and mailboxes are not polled; the VAT lookup, the calendar sync, electronic invoices and payment files are off. | `live` | API, portal, worker | no |
| `APP_ENV_NAME` | Display name of the environment in the app | the database name; in a `live` environment `live` | API, portal, worker | no |
| `SEED_DEV_DATA` | `true` loads the demo company and well-known users on an empty database; requires `AUTH_MODE=dev` | unset | API | no |
| `EXTRA_SEED_DIR` | Directory of `*.sql` files with extra demo data. Read only with `SEED_DEV_DATA=true`. Every start runs the files that have not run yet, in file-name order. When an older database, made before TradoCraft kept a list of these files, meets the setting for the first time, the files that are there then count as run. A database seeded by a later version without this setting does run them. | unset | API | no |
| `VIES_URL` | EU VAT lookup endpoint; `off` or empty switches it off. Always off outside `live`. | the Commission's public REST API | API | no |
| `TYPST_BIN` | Typst executable for PDFs | `typst` (the image sets `/usr/local/bin/typst`) | API, portal, worker | no |
| `TEMPLATE_DIR` | Directory of Typst document templates | `templates` (the image sets `/app/templates`) | API, portal, worker | no |
| `FILE_STORAGE_DIR` | Directory for uploaded files, import spreadsheets, mail attachments and raw e-mails. API, portal and worker must share it. | `data/files` (Compose sets `/var/lib/tradocraft/files`) | API, portal, worker | no |
| `LANGUAGETOOL_CHECK_URL` | Self-hosted LanguageTool endpoint for the helpdesk writing check | unset | API | no |
| `GRAMMALECTE_CHECK_URL` | French checker; when set, French uses it instead of LanguageTool | unset | API | no |
| `WRITING_TOOLS_JSON` | JSON list of external writing tools (`label`, `url`), https; `[]` disables the menu | see `.env.example` | API | no |

## Worker and mail

| Variable | Meaning | Default | Used by | Required |
|---|---|---|---|---|
| `MAIL_TRANSPORT` | `files` (write `.eml` files) or `smtp` | `files` | worker (the API logs the policy) | for real mail |
| `MAIL_FILES_DIR` | Directory for the `.eml` files | `outbox` | worker | no |
| `SMTP_HOST` | SMTP server; required with `MAIL_TRANSPORT=smtp` | none | worker | with smtp |
| `SMTP_PORT` | SMTP port | 587 | worker | no |
| `SMTP_USER`, `SMTP_PASSWORD` | SMTP login | unset | worker | no |
| `SMTP_SECURITY` | `starttls`, `tls` or `none` (none with a login: only localhost) | `starttls` | worker | no |
| `IMAP_HOST` | Incoming mail server for the single, variable-configured mailbox; unset: not fetched | unset | worker | no |
| `IMAP_PORT` | IMAP port | 993 | worker | no |
| `IMAP_USER`, `IMAP_PASSWORD` | IMAP login; both required when `IMAP_HOST` is set | none | worker | with IMAP |
| `IMAP_MAILBOX` | Folder to read | `INBOX` | worker | no |
| `IMAP_TLS` | `false` only for localhost | on | worker | no |
| `HELPDESK_COMPANY_ID` | Company that owns the `IMAP_*` mailbox. Needed when the database does not hold exactly one company. | the only company | worker | sometimes |
| `MAILBOX_SECRET_<NAME>` | Password or client secret of the helpdesk mailbox, or the secret of the Microsoft 365 or Google calendar connection ([[Calendar]]), whose "name of the secret" is `<NAME>`. Never commit a value. | unset | worker | per mailbox |
| `MAILBOX_BIND_<NAME>` | Who may use that secret: `<company id>[:host,host]`. Without it the worker does not use the secret. A Microsoft 365 or Google connection needs only the company id. | unset | worker | per mailbox |
| `EINVOICE_SECRET_<NAME>` | The `<key>:<secret>` of the Peppol access point account whose "name of the secret" is `<NAME>`. Never commit a value. | unset | worker | per company |
| `EINVOICE_BIND_<NAME>` | Who may use it and where it may go: `<company id>:app.recommand.eu`. Without it the worker does not use the secret. | unset | worker | per company |
| `POLL_SECONDS` | Seconds between worker passes (at least 1; 0 stops the worker) | 30 (the Compose files set 15) | worker | no |
| `ALLOW_INBOUND_MAIL_IN_NON_LIVE` | `1` lets a non-live worker fetch mail from a mailbox; only for a dedicated test mailbox, polling marks mail as read | unset | worker | no |
| `ALLOW_EINVOICES_IN_NON_LIVE` | `1` lets a non-live worker send electronic invoices to the access point's test accounts; real accounts are never used outside live | unset | worker | no |

See [[Mail-and-Mailboxes]].

## Customer portal server

| Variable | Meaning | Default | Used by | Required |
|---|---|---|---|---|
| `PORTAL_BIND_ADDR` | Listen address | `127.0.0.1:8090` (Compose sets `0.0.0.0:8090`) | portal | no |
| `PORTAL_RATE_PER_MINUTE` | Requests a minute per client address, all routes; 0 switches it off | 300 | portal | no |
| `PORTAL_LOGIN_RATE_PER_MINUTE` | Login attempts a minute per client address; 0 switches it off | 10 | portal | no |
| `PORTAL_TRUSTED_PROXIES` | Addresses or networks of the reverse proxy whose `X-Forwarded-For` is believed. Without it all customers behind a proxy count as one address. | unset | portal | behind a proxy |
| `PORTAL_REQUEST_TIMEOUT_SECONDS` | Request timeout | 30 | portal | no |

See [[Customer-Portal-Setup]].

## Test-environment scripts

Read by `scripts/envctl` only ([[Environments-and-Testing]]): `ENVCTL_DIR` (default `~/.local/share/tradocraft-envs`), `ENVCTL_PORT_MIN` and `ENVCTL_PORT_MAX` (8100 to 8199), `ENVCTL_API_BIN` (`target/release/tradocraft-api`), `ENVCTL_WORKER_BIN` (`target/release/tradocraft-worker`), `ENVCTL_BIND_HOST` (`127.0.0.1`), `ENVCTL_START_TIMEOUT` (180 seconds), `ENVCTL_MAINTENANCE_DB` (`postgres`) and `ENVCTL_CONFIG` (the file to read the settings from; default `.env`). Without a release build the debug build is used. Backups use `BACKUP_DIR` and related settings: [[Backup-and-Restore]].

## Also read by the code (not in `.env.example`)

| Variable | Meaning | Default | Used by |
|---|---|---|---|
| `RUST_LOG` | Log filter (`tracing` syntax). The Compose files set `info`. | `info,sqlx=warn` | API, portal, worker, MCP |
| `WEB_UI_DIR` | Directory of the built Leptos web UI, mounted at `/app/` when it exists | `crates/web-ui/dist` (the image sets `/app/web-ui`) | API, portal |
| `CUSTOMER_BILLING_LIVE_COMPANIES` | Comma-separated company ids that may post customer billing documents in a `live` environment. Others get 403. Outside `live` it is not needed. Add a company only when sending its invoices and handing them over to its accounting work: the program does not check that. | empty | API |
| `ALLOW_PAYMENT_FILES_IN_NON_LIVE` | `1` lets a non-live environment make the SEPA files of payment runs. Use it only with test data: the bank may accept such a file. | unset (refused) | API |
| `COOCCURRENCE_SECONDS` | Interval of the "often bought together" recomputation | 3600 | worker |
| `RELATIONS_MIN_ORDERS_TOGETHER`, `RELATIONS_MIN_CONFIDENCE` | Thresholds of the product relations (confidence between 0 and 1) | 3 and 0.3 | API |
| `TRADOCRAFT_SCRIPT_DIR` | Directory of `*.json` manifests for the import script runner | unset (no scripts) | API |
| `TRADOCRAFT_READY_FILE` | Path where the API writes its listen address after start (used by the Windows demo launcher) | unset | API |
| `TRADOCRAFT_SHUTDOWN_ON_STDIN` | `1` stops the server when stdin closes (Windows demo launcher) | unset | API, portal, worker |
| `HOSTNAME` | Host name recorded in the worker heartbeat | `unknown` | worker |
| `MCP_RESOURCE_URL` | Public HTTPS URL of the MCP service, ending in `/mcp` | none, required | MCP service |
| `MCP_ISSUER` | Identity provider issuer for the MCP service | none, required | MCP service |
| `MCP_BIND_ADDR` | Listen address of the MCP service; must be loopback (put an HTTPS proxy in front) | `127.0.0.1:8091` | MCP service |

The MCP service (`apps/mcp`) also reads `DATABASE_URL`, `OIDC_MFA_ROLES` and `OIDC_MFA_ACR`. It is not part of the packaged Compose files.

## Secrets

- Never commit `.env`, a password, a client secret or a bootstrap token. Keep `.env` readable only by the account that runs Compose.
- `POSTGRES_PASSWORD`: generate with `openssl rand -hex 16`. `BOOTSTRAP_TOKEN`: `openssl rand -hex 24`, and remove it once the company exists.
- Mailbox passwords and client secrets (also of calendar connections) are not entered in the app: they are `MAILBOX_SECRET_<NAME>` variables of the worker, bound to a company with `MAILBOX_BIND_<NAME>`.
- The identity-provider side needs no client secret: the app is a public client.
- An expired Microsoft 365 client secret stops mail fetching and sending; note its expiry date.
- Backups contain password hashes: encrypt them wherever they leave your own disk ([[Backup-and-Restore]]).
