# Install with Docker

**Purpose.** Start the whole suite (PostgreSQL, API, customer portal server, worker, web) from the prebuilt images of a release.

> **Evaluation only.** The packaged Compose file sets `AUTH_MODE=dev`, `ALLOW_INSECURE_DEV_AUTH=true`, `SEED_DEV_DATA=true` and `APP_ENV_KIND=tutorial`, binds every port to loopback and loads fictitious demo data. Anybody who can reach it can sign in as any user. Do not publish its ports. For a real installation read "Moving to a real installation" below.

## Prerequisites

- Docker with Compose (on Windows: Docker Desktop in Linux container mode).
- `openssl` (or any other way to make a password of letters and digits).
- Internet access to `ghcr.io`.

## Steps

1. Download `docker-compose.yml` from the [release page](https://github.com/TradoCraft/TradoCraft/releases) into an empty folder. (In the repository it is `deploy/docker-compose.release.yml`.) Verify the download first: [[Upgrading-and-Verifying-Releases]].
2. Create the database password. There is no default, and Compose refuses to start without it. Use letters and digits only: it becomes part of the database URL.

   ```bash
   echo "POSTGRES_PASSWORD=$(openssl rand -hex 16)" > .env
   ```

   On PowerShell, set `$env:POSTGRES_PASSWORD` to a value of letters and digits instead.
3. Start the suite:

   ```bash
   docker compose up -d
   ```

4. Open the web UI at `http://localhost:8088`, or the Windows app (`tradocraft-windows-x64.zip`, run `tradocraft_app.exe`) and connect to `http://localhost:8080`.

The first start migrates the database and loads the demo data (the seed runs once, on an empty database).

## What starts

| Service | Image | Notes |
|---|---|---|
| `db` | `postgres:19.0-trixie` | volume `pgdata`, mounted at `/var/lib/postgresql`; health check `pg_isready` |
| `api` | `ghcr.io/tradocraft/tradocraft-backend:<version>` | port 8080; migrates the database; volume `filestorage` |
| `portal-api` | same image, command `tradocraft-portal-api` | port 8090; starts after the API is healthy; never migrates |
| `worker` | same image, command `tradocraft-worker` | mail, imports, reports; writes mail to the `outbox` volume as `.eml` files; no health check (no HTTP port) |
| `web` | `ghcr.io/tradocraft/tradocraft-web:<version>` | unprivileged nginx on port 8080 inside, published as 8088; serves the Flutter web build and proxies `/api/` to the API (upload limit 64 MB) |

Host ports (all `127.0.0.1`): 8080 API, 8090 portal server, 8088 web. The Leptos web UI is served by the API at `http://localhost:8080/app/`; API documentation is at `http://localhost:8080/docs`.

## Pin the version

The image tag is `${TRADOCRAFT_VERSION:-<release>@sha256:...}`: the Compose file of a release has that release, pinned by digest, as its default. To run another release, download that release's matching `docker-compose.yml` (container settings such as the unprivileged `web` listener port `8080` vs. older releases' port `80` must match the image) or set the variable in `.env` when switching between compatible patch releases:

```bash
echo "TRADOCRAFT_VERSION=0.8.0" >> .env
```

Always name a version: a `latest` tag is not published. A `0.x` minor tag (for example `0.5`) receives patch releases only. For a deployment you can pin the image digest after verifying the signature ([[Upgrading-and-Verifying-Releases]]). Images: `ghcr.io/tradocraft/tradocraft-backend` and `ghcr.io/tradocraft/tradocraft-web`.

## Verify

```bash
docker compose ps
curl --fail http://127.0.0.1:8080/health          # prints: ok
curl --fail http://127.0.0.1:8090/health
curl http://127.0.0.1:8080/api/v1/meta/environment   # name, kind, db_name, version; no sign-in needed
```

`docker compose ps` should show `db`, `api` and `portal-api` as healthy. The worker shows no health status. In the app, an administrator sees a warning when the worker is not running.

To use a managed PostgreSQL service instead of the `db` container, see [[External-PostgreSQL]].

## Moving to a real installation

The shipped file is a starting point. What the repository says must change:

- `AUTH_MODE=oidc` and a configured identity provider ([[Sign-in-and-MFA]]); remove `ALLOW_INSECURE_DEV_AUTH`.
- `SEED_DEV_DATA` not `true` (it needs `AUTH_MODE=dev` and creates well-known users), then create the company with the wizard ([[First-Run-and-Bootstrap]]).
- `APP_ENV_KIND` unset or `live` on both the API and the worker (the packaged file says `tutorial`, which also forces mail to files and switches off the EU VAT lookup, the calendar sync and payment files).
- `CUSTOMER_BILLING_LIVE_COMPANIES` on the API with the company's id, if the company makes its invoices in TradoCraft. In a live environment posting is refused without it. Do this only when sending the invoices and handing them over to the accounting work. Add the line to the `environment` of `api` yourself: the packaged file does not have it ([[Configuration-Reference]]).
- A database password of your own, kept in `.env` and not in version control ([[Configuration-Reference]]).
- `CORS_ALLOWED_ORIGINS` set to the origin of the web build, if browsers talk to the API.
- Real mail: `MAIL_TRANSPORT=smtp` and the `SMTP_*` variables, or mailboxes ([[Mail-and-Mailboxes]]).
- Only the portal server published to the internet, behind a TLS reverse proxy ([[Customer-Portal-Setup]]).

Not documented yet: a tested production Compose file and reverse-proxy configuration. The `.env` of a release has not been verified end to end with `AUTH_MODE=oidc`; test it in a clone ([[Environments-and-Testing]]).

## Common problems

- **"set POSTGRES_PASSWORD"** when starting: the `.env` file is missing or not next to the Compose file.
- **API and worker cannot connect after changing the password.** `POSTGRES_PASSWORD` only takes effect when the `pgdata` volume is first created. Set it back, change the role password inside the database (`docker compose exec db psql -U tradocraft -c "ALTER USER tradocraft PASSWORD '...'"`), or start over with `docker compose down -v`, which **deletes all data**.
- **`portal-api` restarts at first.** It waits until the API has migrated an empty database (`restart: on-failure`).
- **API refuses to start with `AUTH_MODE=dev` on a non-loopback address.** Dev sign-in needs `ALLOW_INSECURE_DEV_AUTH=true` there. Docker Engine before 28.0.0 does not isolate loopback-published ports from other hosts on the same network.

More: [[Troubleshooting]].
