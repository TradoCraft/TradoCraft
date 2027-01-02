# Upgrading and verifying releases

**Purpose.** Verify that what you download is what the project published, and move an installation to a newer release without losing data. Background: [docs/RELEASING.md](https://github.com/TradoCraft/TradoCraft/blob/main/docs/RELEASING.md) and the [changelog](https://github.com/TradoCraft/TradoCraft/blob/main/CHANGELOG.md).

## Versions and pinning

TradoCraft uses semantic versioning: a release is the git tag `vX.Y.Z`. One version covers the whole product (API, worker, portal server, web UI, Flutter app and Docker images).

- Before 1.0.0 a **minor** release (0.x.0) may contain breaking changes to the HTTP API, the database schema, configuration variables and the deployment files. They are marked **Breaking** in the changelog, with manual steps where needed.
- A **patch** release (0.x.y) contains only backwards-compatible bug and security fixes. It adds no features, changes no configuration and needs no migration that cannot run unattended.
- Images are tagged `X.Y.Z` and `X.Y`. Pin `0.9` (for example `tradocraft-backend:0.9`) to receive patch releases only; pin `0.9.0` to stay exactly there. `X.Y` moves to a new patch release only after that release passed its smoke test. There is no `latest` tag: always name a version.
- Compose reads the tag from `TRADOCRAFT_VERSION`. Without it, the release's `docker-compose.yml` runs exactly the images of that release, pinned by digest (`X.Y.Z@sha256:...`). Set it in `.env` to choose another tag (for example `0.9`); that replaces the digest pin.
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

   Going from 0.8.0 or older to 0.9.0 or later? Read "Upgrading to 0.9.0" below first: uploaded files have to be moved.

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

## Upgrading to 0.9.0

These steps are for an installation of 0.8.0 or older; a new installation does not need them. Coming from an older version than 0.8.0, also
read "Before you upgrade: supplier countries" below. Save the paid invoices, look for double barcodes and check the standard costs while the
old version still runs, before step 4 of the upgrade procedure. Move the uploaded files between its steps 4 and 5. With Docker, run the queries with
`docker compose exec db psql -U tradocraft tradocraft -c "..."`.

### Paid supplier invoices

Save the list of these invoices first. TradoCraft now works out from registered payments whether an invoice is paid. The mark *paid*,
the payment date and the payment reference of 0.8.0 are removed, and those invoices become **approved**. Keep the result of this query:

```sql
SELECT c.name AS company, s.name AS supplier, i.number, i.invoice_number, i.gross_total, i.currency,
       i.paid_at, i.payment_reference
FROM finance.supplier_invoices i
JOIN core.companies c ON c.id = i.company_id
JOIN purchasing.suppliers s ON s.id = i.supplier_id
WHERE i.status = 'paid'
ORDER BY c.name, i.paid_at, i.number;
```

> **Do not pay these invoices twice.** Once earlier documents are posted to the ledger, the invoices on this list are open like any other, and a
> payment run proposes to pay them. Register their payments under **Accounting > Open items** before you make the first payment run.

### Product barcodes

One barcode (GTIN) can only belong to one product now, also when one of the two is written with a zero in
front. Migration `20270403000001` stops when it finds such a pair, or a
barcode with control characters, and the API does not start. This query must return nothing; otherwise correct the barcodes of those products in the app and run it again:

```sql
SELECT lpad(btrim(barcode), 14, '0') AS gtin, string_agg(code, ', ' ORDER BY code) AS products
FROM products.products
WHERE btrim(barcode) ~ '^([0-9]{8}|[0-9]{12,14})$'
GROUP BY 1 HAVING count(*) > 1
UNION ALL
SELECT 'control character', code FROM products.products WHERE btrim(barcode) ~ '[\x01-\x1f\x7f-\x9f]';
```

Run the query once more after you stopped the programs and before you move the uploaded files: somebody may have added a barcode meanwhile. If it
returns rows then, start the old version again with `docker compose start api portal-api worker`, correct the barcodes, stop the programs and
run the query again. Do not use `docker compose up` here: after step 4 it would start the new version, which runs the migration.

If the upgrade already stopped there, restore the backup with the old version, correct the barcodes and upgrade again.

### Standard costs

The value of the stock on hand starts at the standard cost of each product. Without a standard cost it starts at zero, which also makes the
average cost too low after the next receipt. This query lists the products in stock without one. Enter the **Standard cost** in the product form
before the upgrade, or leave it empty for goods that are worth nothing:

```sql
SELECT c.name AS company, p.code, sum(b.quantity) AS in_stock
FROM inventory.stock_balances b
JOIN inventory.locations l ON l.id = b.location_id AND l.kind = 'internal'
JOIN products.products p ON p.id = b.product_id
JOIN core.companies c ON c.id = b.company_id
WHERE COALESCE(p.standard_cost, 0) = 0
GROUP BY c.name, p.code HAVING sum(b.quantity) > 0
ORDER BY c.name, p.code;
```

### Moving the uploaded files

Uploaded files are in other folders than before. Until they are moved, every attachment, picture and signature from before
the upgrade is reported as missing. Stop the programs and make a backup first, files included ([[Backup-and-Restore]]). The
backup script on that page starts the programs again when it is done: stop them once more, and keep them stopped until the new version starts.
Now run the last check of the barcodes, and the one of the supplier countries if you come from a version before 0.8.0: once the files are moved,
the old version no longer finds them. When these checks return nothing and the programs are stopped for the last time, save the list of paid invoices again
and use that one: somebody may have marked an invoice as paid meanwhile. Running the command below twice does no harm.

With Docker, in the folder of `docker-compose.yml`:

```bash
docker compose stop api portal-api worker
```

```bash
docker compose run --rm --no-deps -T --workdir /var/lib/tradocraft/files --entrypoint bash api -c '
find . -path "./.*" -prune -o -type f -name "????????-????-????-????-????????????" -print | while read -r f; do
  n=${f##*/}; h=${n//-/}; d=${h:28:2}/${h:30:2}
  [ "$f" = "./$d/$n" ] && continue
  mkdir -p "$d" && mv -n "$f" "$d/" && echo moved
done | wc -l'
```

Without Docker, as the user that runs TradoCraft, with `bash` (it does not work with `sh`). If it says `is not set`, set `FILE_STORAGE_DIR` to the folder of the uploaded files
first, as a full path; without that variable TradoCraft uses `data/files` in the folder it is started from:

```bash
cd "${FILE_STORAGE_DIR:?is not set}" && bash -c '
find . -path "./.*" -prune -o -type f -name "????????-????-????-????-????????????" -print | while read -r f; do
  n=${f##*/}; h=${n//-/}; d=${h:28:2}/${h:30:2}
  [ "$f" = "./$d/$n" ] && continue
  mkdir -p "$d" && mv -n "$f" "$d/" && echo moved
done | wc -l'
```

It prints how many files it moved. Run it once more: it must print `0`, without error messages. A message means that a file could not be moved: check
that the user may write in the folder and run the command again. Then go on with step 5 of the procedure, and open an old attachment to check. The
empty folders that are left behind do no harm.

**A backup made with 0.8.0 or earlier** has the files in the old folders: after you restore it for use with 0.9.0, move them again in the same way.

If you rehearse on a clone with the new `envctl`, it looks for the files in the new folders. Copy the live file storage, run the command in the copy, and set `FILE_STORAGE_DIR` to the copy before you clone. Do not move the live files while the old version still runs.

The **Windows demo** keeps its data in the old folders too. Use **Reset Demo** to start again with the new version.

### What works differently afterwards

- **VAT rates.** A quotation, purchase order or supplier invoice that needs a VAT rate nobody has set is now refused. Older versions used 0 % without saying so. Check the VAT rates of the countries you trade with ([[Company-Settings]]).
- **Mail about activities.** The worker mails people their open activities that are due or overdue, each activity once. The first mail after the upgrade lists all of them. Everybody can switch this off in their calendar settings ([[Calendar]]).
- **Supplier invoices for goods that have not arrived** can no longer be approved, also not with a reason.
- **Your own folder of document templates** (`TEMPLATE_DIR`) needs the new files `customer_statement.typ`, `financial_report.typ`, `labels.typ`, `package_labels.typ` and `packing_slip.typ`. Without them those documents cannot be made. `customer_invoice.typ` has a new block that prints the payment reference and the IBAN.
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
(`docker compose stop api portal-api worker`, which leaves the database running) and before you
move the uploaded files: that final check is the one that counts. If it returns rows, start the stopped containers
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
