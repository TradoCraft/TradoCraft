# Requirements and sizing

**Purpose.** Know what you need before you install.

## Target size

The roadmap targets a manufacturing or service company with **20 to 50 users** ([ROADMAP](https://github.com/TradoCraft/TradoCraft/blob/main/docs/ROADMAP.md)). There are no published sizing figures (CPU, memory, database size per user). Not documented yet: measured sizing. Size the machine from your own test with the customer's imported data ([[Environments-and-Testing]]).

## Software

| Part | What | Source |
|---|---|---|
| Database | PostgreSQL. The packaged Compose file uses `postgres:19.0-trixie`; the README lists PostgreSQL 16 as the prerequisite, and the project's tests run on 16 | `deploy/docker-compose.release.yml`, README |
| Backend image | `ghcr.io/tradocraft/tradocraft-backend`: the API, the worker, the customer portal server and the Typst PDF renderer | `Dockerfile` |
| Web image | `ghcr.io/tradocraft/tradocraft-web`: the Flutter web build behind nginx | `deploy/Dockerfile.web` |
| Container runtime | Docker with Compose. On Windows: Docker Desktop in Linux container mode | README |

The `docker-compose.yml` in the root of the repository builds the images from source and is for development. Use the release file for installations and pin the PostgreSQL version you have tested.

## Services and ports (packaged release)

| Service | Port in the container | Published on the host (loopback only) |
|---|---|---|
| `api` (staff API, also serves the Leptos web UI at `/app/`, API docs at `/docs`) | 8080 | `127.0.0.1:8080` |
| `portal-api` (customer portal, public knowledge base, surveys) | 8090 | `127.0.0.1:8090` |
| `web` (Flutter web behind unprivileged nginx, proxies `/api/` to the API) | 8080 | `127.0.0.1:8088` |
| `db` | 5432 | not published |
| `worker` | none (no HTTP port) | none |

The worker is required for mail, large imports, scheduled reports and the helpdesk. It also does the automatic planning, the planned stock counts, the monthly depreciation, electronic invoices and the calendar sync. Without it the app warns administrators.

## Disk

Three places hold data:

- **PostgreSQL volume** (`pgdata`): all business data.
- **File storage** (`filestorage`, `FILE_STORAGE_DIR`): uploaded files, import spreadsheets, mail attachments and raw e-mails. The API, the portal server and the worker must share the same directory.
- **Backups**: `scripts/backupctl` keeps 7 daily, 4 weekly and 6 monthly physical backups of the whole PostgreSQL server and needs free disk for one restore when it verifies; put `BACKUP_DIR` on another disk than the database ([[Backup-and-Restore]]).

No size figures are published. Backups are physical copies of the whole server, so size the backup disk from your own measurements.

## Clients

| Client | Where it runs |
|---|---|
| Leptos web UI | in a browser at `/app/` of the API; it covers only some workflows so far (see the roadmap) |
| Flutter web app | in a browser, from the `web` service (`http://localhost:8088` in the packaged setup) |
| Flutter app | Windows (`tradocraft-windows-x64.zip`) and Android. Linux: build it from source. The repository has no iOS project |
| Customer portal | a separate Flutter web build ([[Customer-Portal-Setup]]) |

Barcode scanners: USB and Bluetooth scanners that type the code like a keyboard work on a PC and in the browser. On Android, the camera and handhelds such as Zebra and Honeywell work too ([ADR 0125](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0125-barcodes-and-scanning.md)). The project has not tried every device, so test yours first.

Not documented yet: a supported-browser list.

## Network

- Browsers on another origin than the API need it listed in `CORS_ALLOWED_ORIGINS`.
- Identity provider URLs must be https and public (plain http only for local development).
- The EU VIES lookup (company data from a VAT number) goes to the European Commission's service unless you set `VIES_URL=off`.
- The worker calls these services when you use them: Microsoft 365 mailboxes and calendars (`login.microsoftonline.com`, `graph.microsoft.com`), Google calendars (`oauth2.googleapis.com`, `www.googleapis.com`), the Peppol access point (`app.recommand.eu`), and your own mail servers. Allow them in the firewall.
- Put TLS in front of everything that is reachable; the bootstrap token travels in a request body.

Next: [[Install-with-Docker]].
