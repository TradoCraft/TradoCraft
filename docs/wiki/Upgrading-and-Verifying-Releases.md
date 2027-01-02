# Upgrading and verifying releases

**Purpose.** Verify that what you download is what the project published, and move an installation to a newer release without losing data. Background: [docs/RELEASING.md](https://github.com/TradoCraft/TradoCraft/blob/main/docs/RELEASING.md) and the [changelog](https://github.com/TradoCraft/TradoCraft/blob/main/CHANGELOG.md).

## Versions and pinning

TradoCraft uses semantic versioning: a release is the git tag `vX.Y.Z`. One version covers the whole product (API, worker, portal server, web UI, Flutter app and Docker images).

- Before 1.0.0 a **minor** release (0.x.0) may contain breaking changes to the HTTP API, the database schema, configuration variables and the deployment files. They are marked **Breaking** in the changelog, with manual steps where needed.
- A **patch** release (0.x.y) contains only backwards-compatible bug and security fixes. It adds no features, changes no configuration and needs no migration that cannot run unattended.
- Images are tagged `X.Y.Z` and `X.Y`. Pin `0.8` (for example `tradocraft-backend:0.8`) to receive patch releases only; pin `0.8.0` to stay exactly there. `X.Y` moves to a new patch release only after that release passed its smoke test. There is no `latest` tag: always name a version.
- Compose reads the tag from `TRADOCRAFT_VERSION`. Without it, the release's `docker-compose.yml` runs exactly the images of that release, pinned by digest (`X.Y.Z@sha256:...`). Set it in `.env` to choose another tag (for example `0.8`); that replaces the digest pin.
- For a deployment of your own you can pin the image digest that verification printed (`image: ghcr.io/tradocraft/tradocraft-backend@sha256:...`).

Database migrations only move forward. **There is no supported downgrade.** Going back means restoring a backup ([[Backup-and-Restore]]).

## Verify a download

Releases are signed with [cosign](https://docs.sigstore.dev/cosign/overview/) in keyless mode: the release workflow proves its identity to Sigstore and the signatures are logged in the public Rekor log. There is no key to manage. Images are signed by digest; `SHA256SUMS` is signed as a file and its bundle `SHA256SUMS.sigstore.json` is attached to the release. The release files are `docker-compose.yml`, `tradocraft-windows-x64.zip`, the Windows demo files, the software bill of materials `tradocraft.cdx.json` (CycloneDX), `SHA256SUMS` and `SHA256SUMS.sigstore.json`.

**Prerequisite:** `cosign` installed.

Verify the images (replace `X.Y.Z`; the identity is this repository's release workflow on that tag):

```bash
cosign verify ghcr.io/tradocraft/tradocraft-backend:X.Y.Z \
  --certificate-identity-regexp '^https://github\.com/TradoCraft/TradoCraft/\.github/workflows/release\.yml@refs/tags/vX\.Y\.Z$' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

The same command works for `tradocraft-web`. Verify the downloaded files:

```bash
cosign verify-blob SHA256SUMS --bundle SHA256SUMS.sigstore.json \
  --certificate-identity-regexp '^https://github\.com/TradoCraft/TradoCraft/\.github/workflows/release\.yml@refs/tags/vX\.Y\.Z$' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
sha256sum --check --ignore-missing SHA256SUMS    # on Windows: Get-FileHash -Algorithm SHA256 <file>
```

Both `cosign` commands must succeed and print a verified result, and `sha256sum` must say `OK` for every file you downloaded. The repository owner in the identity is written as in the GitHub URL (`TradoCraft`); the image path in the registry is lower case.

Notes from the release document: Windows binaries are not Authenticode-signed, so SmartScreen may warn when the demo or the app starts; the checksum signature is the integrity check. The commands above verified the v0.6.0 release with cosign 2.5.2. Tell the project if one of them fails.

## Upgrade procedure

1. **Read the changelog** for every version between yours and the target. Look for **Breaking** items under *Changed* and *Removed*, and for the *Upgrade notes* section of each version. Examples of what to look for: a configuration variable that now stops the start (for example `CORS_ALLOWED_ORIGINS=*` with `AUTH_MODE=dev` or a live environment), a deployment file change (for example `POSTGRES_PASSWORD` no longer has a default), a changed database major version in a development file.
2. **Back up** and verify the backup:

   ```bash
   scripts/backupctl backup
   scripts/backupctl verify latest
   ```

   Going from 0.8.0 or older to a version after 0.8.0? Read "Before you upgrade: from 0.8.0 to a later version" below first: uploaded files have to be moved.

3. **Rehearse on a clone** (recommended for minor releases): clone live into a test environment, start the new build against it and run the checks of step 6 ([[Environments-and-Testing]]). The new instance migrates the clone at start.
4. **Update the version and the deployment files.** Download the release's `docker-compose.yml` and compare it with yours (keep your own settings), verify it as above, and set the version:

   ```bash
   sed -i 's/^TRADOCRAFT_VERSION=.*/TRADOCRAFT_VERSION=X.Y.Z/' .env    # or add the line
   ```

   If you keep your own copy of the document templates, merge the changes of the new `templates/` into it ([[Document-Templates]]).
5. **Pull and start:**

   ```bash
   docker compose pull
   docker compose up -d
   ```

   The API applies the pending migrations at start, before it listens. The portal server never migrates and the worker starts after the API is healthy, so all three must run the same version. If you run the programs without Docker, start the API first; `tradocraft-api migrate` applies the pending migrations and exits.
6. **Verify:**

   ```bash
   docker compose ps                                         # db, api and portal-api healthy
   docker compose images api portal-api worker web           # confirm every service runs the new version tag
   curl --fail http://127.0.0.1:8080/health                  # prints: ok
   docker compose logs api | tail                            # no migration error
   ```

   On `test` and `tutorial` environments, `GET /api/v1/meta/environment` also returns the `version` and `db_name` fields; on `live` installations those two fields are intentionally returned empty so the unauthenticated endpoint does not disclose them.

   In the app sign in, open a recent quotation and an attachment, and check that an administrator sees no worker warning. Then take a new backup.

If it goes wrong, stop the programs, restore the backup you took in step 2 together with the old version tag, and report the problem. Do not try to run an older program against a migrated database.

## Before you upgrade: from 0.8.0 to a later version

These steps are for an installation of 0.8.0 or older that goes to a version after 0.8.0. A new installation does not need them.

### Moving the uploaded files

Later versions keep uploaded files in other folders. The files that are already stored have to be moved once. If you skip this, the records stay but their attachments, photos and raw e-mails are not found. Do it between step 4 and step 5 of the upgrade procedure:

1. Stop the programs: `docker compose stop api portal-api worker`.
2. Make a backup of this moment, files included ([[Backup-and-Restore]]). The backup script on that page starts the programs again when it is done: stop them once more with the command of step 1, and keep them stopped until the new version starts.
3. Run this in the storage folder (`FILE_STORAGE_DIR`), with bash and as the user that owns the files:

   ```bash
   find . -path "./.*" -prune -o -type f -print | while read -r f; do n=${f##*/}; h=${n//-/}; d=${h:28:2}/${h:30:2}; mkdir -p "$d"; mv -n "$f" "$d/"; done
   ```

   With Docker Compose the folder is in the `filestorage` volume. Run the same command in a container (the project has not tested this form):

   ```bash
   docker compose run --rm --no-deps --entrypoint bash -w /var/lib/tradocraft/files api -c \
     'find . -path "./.*" -prune -o -type f -print | while read -r f; do n=${f##*/}; h=${n//-/}; d=${h:28:2}/${h:30:2}; mkdir -p "$d"; mv -n "$f" "$d/"; done'
   ```

   Messages that say `not replacing` are harmless: that file is in its new place already. You can run the command again.
4. Check that every file was moved. Run this in the same folder (with Docker Compose in the same way, in a container). It lists the files that are not in their new place, so it must print nothing:

   ```bash
   find . -path "./.*" -prune -o -type f -print | while read -r f; do n=${f##*/}; h=${n//-/}; [ "$f" = "./${h:28:2}/${h:30:2}/$n" ] || echo "$f"; done
   ```
5. Continue with step 5 of the upgrade procedure. Then open an old attachment to check.

If you rehearse on a clone with the new `envctl`, it looks for the files in the new folders. Copy the live file storage, run the command in the copy, and set `FILE_STORAGE_DIR` to the copy before you clone. Do not move the live files while the old version still runs.

### Product barcodes

Migration `20270403000001` stops with `product barcodes cannot be moved to inventory.product_barcodes` when two products have the same barcode number, or when a barcode holds control characters. The same number with and without a leading zero counts as the same. List those products first, on the live database:

```sql
SELECT string_agg(code || ' (' || btrim(barcode) || ')', ', ' ORDER BY code) AS products
FROM products.products
WHERE btrim(barcode) ~ '^([0-9]{8}|[0-9]{12,14})$'
GROUP BY lpad(btrim(barcode), 14, '0')
HAVING count(*) > 1
UNION ALL
SELECT code FROM products.products WHERE btrim(barcode) ~ '[\x01-\x1f\x7f-\x9f]';
```

Change or clear the barcode of the products it lists, until it returns nothing. Run it once more after you stopped the programs, just before you start the new version: somebody may have added a barcode meanwhile.

### What works differently afterwards

- **VAT rates.** A quotation, purchase order or supplier invoice that needs a VAT rate nobody has set is now refused. Older versions used 0 % without saying so. Check the VAT rates of the countries you trade with ([[Company-Settings]]).
- **Supplier invoices marked as paid** become approved. Whether an invoice is paid now follows from the payments in the ledger.
- **Supplier invoices for goods that have not arrived** can no longer be approved, also not with a reason.
- **Your own copy of the document templates** needs the new files `customer_statement.typ`, `financial_report.typ`, `labels.typ`, `package_labels.typ` and `packing_slip.typ`. Without them those documents cannot be made. `customer_invoice.typ` has a new block that prints the payment reference and the IBAN.
- **Scripts that use the API**: a product has `barcodes` in place of `barcode`, and `mark-paid` of supplier invoices is gone. The changelog lists every change marked **Breaking**.

## Before you upgrade: supplier countries

From migration `20270321000001` (in 0.8.0) a supplier's country must be a two-letter code such as `DE`,
because it decides whether purchase-order lines get domestic VAT. The migration corrects codes written in
lower case or with spaces. Any other value (`Germany`, `D`, an empty text) stops it with a check
constraint error naming `suppliers_country_check`, and the API does not start. Run this on the live
database before step 4 of the upgrade procedure:

```sql
SELECT c.name AS company, s.code, s.name, s.country
FROM purchasing.suppliers s
JOIN core.companies c ON c.id = s.company_id
WHERE upper(btrim(s.country)) !~ '^[A-Z]{2}$'
ORDER BY c.name, s.name;
```

With Docker: `docker compose exec db psql -U tradocraft tradocraft -c "..."`. If it returns rows, open each
supplier in the app and choose its country, then run the query again until it returns nothing. The
migration does not guess a code.

The old version still accepts any two characters (such as `12`), so a supplier saved after that check
can stop the migration all the same. Run the query once more after the old programs are stopped
(`docker compose stop api portal-api worker`, which leaves the database running) and right before
step 5: that final check is the one that counts. If it returns rows, start the stopped containers
again with `docker compose start api portal-api worker`, correct those suppliers, then stop them and
run the final check again. Do not use `docker compose up` here: after step 4 it would start the new
version, which runs the migration.

If the upgrade already stopped at this migration, restore the backup with the old version, correct the
suppliers and upgrade again.

## A failed migration

The API migrates at start and stops with the error `running migrations` when a migration fails. Its log shows the cause; the database keeps the migrations that completed. The one failure that the project documents is a checksum mismatch:

```
migration 20270103000001 was previously applied but has been modified
```

sqlx stores a checksum of every applied migration file and refuses to start when an applied file no longer matches. Migration files are frozen: never edit a file under `migrations/`, even a comment. This particular error affected databases that applied migrations `20270103000001` to `20270106000001` while the repository was at commit `92c6bb2`; databases created from the original files are unaffected. If you see it:

1. Stop the API and the worker.
2. Back up first: `pg_dump -Fc "$DATABASE_URL" -f tradocraft-before-checksum-fix.dump`.
3. Follow the steps of the [migration checksum runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/sqlx-migration-checksums.md). It compares the stored checksums with the two known file versions and updates only the affected rows. If the stored checksum equals **neither** version, stop: the file was changed in some other way and you must not run the update.
4. Start the API again; it validates every checksum and applies what is still pending.

Any other migration error: do not edit the database by hand. Keep the log, restore the backup and report it.

## Common problems

| Symptom | Cause and fix |
|---|---|
| Compose refuses to start: `set POSTGRES_PASSWORD` | The password has no default. Put `POSTGRES_PASSWORD=...` in `.env`. An existing `pgdata` volume keeps the password it was created with. |
| The API stops at start naming `CORS_ALLOWED_ORIGINS` | A wildcard `*` is refused with `AUTH_MODE=dev` or in a live environment. List the origins explicitly. |
| The API fails with `was previously applied but has been modified` | See "A failed migration". |
| The API fails at migration `20270321000001` with `suppliers_country_check` | A supplier's country is not a two-letter code. See "Before you upgrade: supplier countries". |
| The API fails at migration `20270403000001` with `product barcodes cannot be moved` | Two products have the same barcode number, or a barcode holds control characters. The message names the products. See "Product barcodes". |
| After the upgrade, old attachments and photos do not open | The uploaded files were not moved. See "Moving the uploaded files". |
| The portal server stops with an error about a missing table or `portal_url` | It started before the API migrated, or runs an older version. Start the API first and keep the versions equal. |
| `cosign verify` fails | Check the version in the identity, the issuer and the image path. Do not run an image that does not verify. |
| `sha256sum` reports `FAILED` | The download is damaged or changed. Download it again. |

Related: [[Install-with-Docker]], [[Troubleshooting]], [[Integrator-Guide]].
