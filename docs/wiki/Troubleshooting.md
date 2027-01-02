# Troubleshooting

**Purpose.** Find the cause and the fix of the problems an integrator meets most often. Every row comes from the repository's code, runbooks or changelog. A problem that is not here: read the log of the program first (`docker compose logs api`, `docker compose logs worker`, `docker compose logs portal-api`).

## First checks

```bash
docker compose ps                                          # db, api and portal-api should be healthy
curl --fail http://127.0.0.1:8080/health                   # staff API: prints "ok"
curl --fail http://127.0.0.1:8090/health                   # portal server: prints "ok"
curl http://127.0.0.1:8080/api/v1/meta/environment         # name and kind (no sign-in); outside live also database name and version
```

The worker has no HTTP port and no health status. Its health is shown in the app: an administrator sees an amber strip when no worker has run (see below).

## Start and configuration

| Symptom | Cause | Fix |
|---|---|---|
| Compose stops with `set POSTGRES_PASSWORD` | There is no default database password. | Put `POSTGRES_PASSWORD=<letters and digits>` in `.env` next to the Compose file, or export it ([[Install-with-Docker]]). |
| API and worker cannot connect to the database after you changed `POSTGRES_PASSWORD` | The variable takes effect only when the `pgdata` volume is first created. | Set it back, or change the role's password inside the database (`docker compose exec db psql -U tradocraft -c "ALTER USER tradocraft PASSWORD '...'"`). `docker compose down -v` also works but **deletes all data**. |
| The API refuses to start; the message starts with `CORS_ALLOWED_ORIGINS:` and says `*` (every origin) is refused | A wildcard origin is refused with `AUTH_MODE=dev` and in a live environment. | List the origins explicitly, for example `CORS_ALLOWED_ORIGINS=https://app.example.com` ([[Configuration-Reference]]). |
| The API stops at start with an error about `APP_ENV_KIND` | Only `live`, `test` and `tutorial` are accepted. | Correct the value ([[Environments-and-Testing]]). |
| The API in a container refuses `AUTH_MODE=dev` on `0.0.0.0` | Dev authentication refuses non-loopback binds unless acknowledged. | Do not use dev authentication on a reachable server. Use `AUTH_MODE=oidc` ([[Sign-in-and-MFA]]). The shipped Compose file sets `ALLOW_INSECURE_DEV_AUTH` only because its ports are bound to loopback. |
| The browser app cannot call the API (CORS error in the console) | With real sign-in only the origins in `CORS_ALLOWED_ORIGINS` are answered. Desktop and mobile apps are unaffected. | Add the origin of the web build. |
| Setting up the first company: the setup endpoint answers 404 | Outside `AUTH_MODE=dev` the bootstrap endpoint is disabled unless `BOOTSTRAP_TOKEN` is set. | Set a long random `BOOTSTRAP_TOKEN` and send it; unset it again afterwards ([[First-Run-and-Bootstrap]]). |
| The portal server stops with "no portal origin is known" | No company has a `portal_url` and `PORTAL_ALLOWED_ORIGINS` is empty. | See [[Customer-Portal-Setup]]. |

## Sign-in

| Symptom | Cause | Fix |
|---|---|---|
| A user is refused at the first sign-in although the identity provider accepted the password | The provider's e-mail policy is `require_verified_claim` (the default) and the token does not carry the claim (`email_verified` by default) as true. The refusal reason reads "the claim email_verified does not confirm the e-mail address". | Make the user's e-mail verified at the provider. Some providers do not send the claim for every user (Entra accounts without a verified domain, guests, some tenants). Only if you trust the provider's addresses, change the provider's e-mail policy to `trust_provider_email`. Use the provider's **Test** function with a real token to see the decision ([[Sign-in-and-MFA]]). |
| Users who signed in before database providers existed are refused | Their stored subject is the bare `sub`, which a database provider never accepts. | Follow the migration steps in the [identity provider runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/identity-provider-setup.md). |
| A user of the staff API gets 403 for a covered role | A token without multi-factor evidence for a role that requires it. | See the MFA section of the same runbook. |

## Worker, mail and test environments

| Symptom | Cause | Fix |
|---|---|---|
| Administrators see an amber strip: the background worker is unreachable or never seen, and e-mail is paused | The worker writes a heartbeat at the start of every pass. It counts as down when the last beat is older than three polling intervals plus a minute (`POLL_SECONDS` sets the interval; the strip says since when). A fresh installation without a worker shows it too. | Start the worker (`docker compose up -d worker`); check `docker compose logs worker`. When it comes back after a gap it mails the active administrators about the outage. After a restore from backup that mail is expected. |
| Posting an invoice is refused with "Live customer billing is disabled for this company" | In a live environment only the companies in `CUSTOMER_BILLING_LIVE_COMPANIES` may post invoices and credit notes. | When sending the invoices and handing them over to the accounting work, add the company's id to that variable of the API and restart it. With Docker Compose use `docker compose up -d api`: a plain restart keeps the old value ([[Configuration-Reference]]). |
| "payment files are made and given out only in a live environment" | The environment is a test or tutorial environment. This keeps a copy of live data from making a file the bank accepts. | Make the file in the live environment. For a trial with test data, see `ALLOW_PAYMENT_FILES_IN_NON_LIVE` in [[Configuration-Reference]]. |
| No mail is sent from a test or tutorial environment | By design: in every environment that is not `live`, mail is written as `.eml` files and the mailbox is not polled. The packaged Compose file runs as `tutorial`. | Look in the outbox folder (`MAIL_FILES_DIR`, in the packaged file the `outbox` volume; for `envctl` environments `ENVCTL_DIR/envs/<name>/outbox`). Real mail needs `APP_ENV_KIND=live` and `MAIL_TRANSPORT=smtp` ([[Mail-and-Mailboxes]]). |
| No mail is sent in the live environment | The worker is not running, or `MAIL_TRANSPORT` is still `files` (the default), or the SMTP settings are wrong. | Check the worker, then `MAIL_TRANSPORT=smtp` and `SMTP_HOST`, `SMTP_USER`, `SMTP_PASSWORD`. |
| Portal login links never arrive | The company has no `portal_url`, the contact has no portal access or e-mail address, or the worker does not send real mail. | See [[Customer-Portal-Setup]]. |
| After a restore, mail is sent twice | Mail that was queued in the backup is sent again when the worker starts. | Cancel it before starting the worker; see [[Backup-and-Restore]]. |
| Documents (PDF) are not created | `typst` is missing (`TYPST_BIN`) or `TEMPLATE_DIR` is wrong. | See [[Document-Templates]]. |

## Upgrade and migrations

| Symptom | Cause | Fix |
|---|---|---|
| The API stops with `migration 20270103000001 was previously applied but has been modified` (or another version) | sqlx stores a checksum for every applied migration and refuses to start when a file no longer matches. Migration files are frozen. | Follow the [migration checksum runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/sqlx-migration-checksums.md): back up, compare the stored checksum with the known versions, and update only the affected rows. If the stored checksum matches neither known version, stop. See [[Upgrading-and-Verifying-Releases]]. |
| The API stops with `product barcodes cannot be moved to inventory.product_barcodes` | Two products have the same barcode number, or a barcode holds control characters. | Correct the products that the message names. See [[Upgrading-and-Verifying-Releases]], "Product barcodes". |
| After an upgrade from 0.8.0 or older, old attachments and photos do not open | The uploaded files have to be moved to new folders once. | See [[Upgrading-and-Verifying-Releases]], "Moving the uploaded files". |
| A quotation, purchase order or supplier invoice is refused with "no ... VAT rate is set for ..." | Nobody has set that VAT rate for the country and the date. | Add the rate under **VAT rates** ([[Company-Settings]]), or fill in the rate on the line. |
| The portal server stops with an error about a missing table | It runs before the API has migrated, or a different version. | Start the API first; keep all programs on the same version. |
| You need to go back to the previous version | Migrations only move forward; there is no downgrade. | Restore the backup taken before the upgrade, with the old version tag. |

## Importing

Open the job's error report (columns `row`, `column`, `message`) and look the message up here. All errors are listed together and nothing is written while any exists ([[Importing-Data]]).

| Symptom or message | Cause | Fix |
|---|---|---|
| No Import tab, or 403 | The user lacks `imports.admin` or the entity's write permission. | Grant them ([[Users-Roles-and-Modules]]). |
| A header error | An unknown or duplicate column, or a missing key column. | Map the file's columns to the fields, or rename them to the names in [[Import-Entity-Reference]]. |
| `unknown price zone ...`, `unknown product ...`, `Use an active customer code.`, `unknown customer code ...` | The record the row refers to does not exist, is inactive, or the code differs. | Import the entities in the order given in [[Importing-Data]]. |
| `... is required for a new customer` (`price_zone_code`, `name`) or `vat_rate is required for a new product` | A new record needs those columns. | Add them to the file. |
| `the price of ... is in effect since ...; add a new dated price instead` | A price already in effect is history. | Give the changed price a new `valid_from`. |
| `An opening balance has already been posted. Use a stock adjustment to correct it.` | A different quantity for a balance that was posted. With "... has already been posted at another cost" the quantity is the same but the unit cost differs. | Another quantity: correct it with a stock adjustment in the app. Another cost: a stock adjustment does not change the cost that was posted; put the posted cost in the file, or leave the column out. |
| `This ... was already imported with different values. Correct it in Sales.` (or Helpdesk) | A source number that was imported before now differs. | Correct the record in the app, or use a new source number. |
| A job stays `queued` | The worker is not running. | Start the worker. |
| A job fails with "the import was interrupted before it finished; check the data and run it again" | The API stopped while it ran the import. Nothing is applied unattended. | Check the data and run it again. |
| A job fails with "the import stopped three times without finishing" | The worker stopped three times while running it. | Check the worker log and the file size; split the file. |
| The file is refused | It is `.xls`, `.xlsb` or another archive, or beyond the limits (5 MiB and 20,000 rows at once; 50 MiB and 200,000 rows as a job). | Save as XLSX, ODS or CSV, or split it. |

## Bank statements

A file is imported as a whole or not at all ([[Bank-Statements]]).

| Symptom or message | Cause | Fix |
|---|---|---|
| `... is not an active bank account of the company: add it first` | The IBAN or the currency of the file is not known, or the bank account is switched off. | Look under **Accounting > Bank > Bank accounts**. If it is there as inactive, open it and switch it on: adding it again is refused. Otherwise add it. |
| `the statement of ... was imported before` | A statement in the file is here already. Nothing of the file was imported, also not the statements that are new. | If the file has only this statement, there is nothing to do. If it has new ones too, download those from the bank in a file without this one. |
| `the journal has no default account: add one to the journal` | The journal does not say which account is the bank. | Set the default account of the journal. |
| `the bank wrote another statement after this one: the file is not complete` | The CODA file was cut off after a statement. | Download it from the bank again. |
| `it has more than one document` | Several CAMT.053 files were put together in one. | Import each of them as a file of its own. |
| The file is damaged or does not add up | It was changed or cut off, or it is no CODA or CAMT.053. | Download it from the bank again. |

## Backups

See the table "Common problems" in [[Backup-and-Restore]] (`must be superuser or replication role`, `requested WAL segment ... has already been removed`, `no PostgreSQL 16 server programs`, `another backupctl backup or prune is running`).

Related: [[Integrator-Guide]].
