# External PostgreSQL

**Purpose.** Run TradoCraft against a PostgreSQL server you do not run in Docker yourself, for example a managed database from a hosting provider (UpCloud, and similar services).

> **Read "TLS" first.** The released backend images are built without TLS support for PostgreSQL connections. A managed database that only accepts TLS connections cannot be reached directly until that changes or you use the workaround below.

## What stays the same

A managed database replaces only the `db` container of [[Install-with-Docker]]. You still need a machine for the other services:

- the API, the customer portal server, the worker and the web container (Docker with Compose);
- the **file storage** directory, which the API, portal server and worker must share ([[Requirements-and-Sizing]]).

Nothing in the repository needs a PostgreSQL superuser. The migrations create two extensions, `unaccent` and `pg_trgm`, and both can be created by the owner of the database.

## Prepare the database

1. Choose a PostgreSQL version. The README lists **16** as the prerequisite. Take the newest stable version your provider offers at 16 or above, and do not use a preview or beta version for business data. The packaged Compose file uses 19, but only for its own container.
2. Create an empty database and a role of its own that **owns** it. Do not run the application as the provider's administrator account.

   ```sql
   CREATE ROLE tradocraft LOGIN PASSWORD '<letters and digits>';
   CREATE DATABASE tradocraft OWNER tradocraft;
   ```

   Use letters and digits in the password: it becomes part of the connection URL. If the provider generated a password with other characters, percent-encode them in the URL.
3. Allow the connection. Managed services usually filter by source address: add the public or private address of the machine that runs TradoCraft. Prefer a private network between the two.
4. Note host, port, database and role. Providers often use a port other than 5432.

## Connection string

```
DATABASE_URL=postgresql://tradocraft:PASSWORD@db-host:PORT/tradocraft
```

The API migrates the database at its first start. Every service reads the same `DATABASE_URL` ([[Configuration-Reference]]). `PORTAL_DATABASE_URL` can give the portal server its own connection.

## TLS

The backend is built with `sqlx` without a TLS feature. With `?sslmode=require` in the URL, the API stops with "TLS upgrade required by connect options but SQLx was built without TLS support enabled". Without it, the client connects in plain text, which a TLS-only server refuses.

Options:

- **Private network with plain text.** Only if your provider accepts unencrypted connections on its private network. Check this on your instance; many managed services do not.
- **A local TLS proxy.** Run a small TLS client in front of the database, for example `stunnel` in client mode on the Docker host or as another container, and point `DATABASE_URL` at it. Verify the server certificate against the provider's CA. Not tested by the project.
- **A backend build with TLS.** Enabling a TLS feature of `sqlx` in the workspace `Cargo.toml` and building your own image removes the need for a proxy. Not part of the released images.

Not documented yet: a tested TLS setup. Rehearse it in a test environment ([[Environments-and-Testing]]) before you rely on it.

## Compose files

Download `docker-compose.yml` as in [[Install-with-Docker]], then create `docker-compose.override.yml` next to it. Compose reads it automatically. It needs Docker Compose 2.24 or later (`!reset`).

```yaml
services:
  db:
    profiles: ["local-db"]      # not started
  api:
    depends_on: !reset null     # no local db to wait for
    environment:
      DATABASE_URL: ${DATABASE_URL:?set DATABASE_URL}
  portal-api:
    environment:
      DATABASE_URL: ${DATABASE_URL:?set DATABASE_URL}
  worker:
    environment:
      DATABASE_URL: ${DATABASE_URL:?set DATABASE_URL}
```

In `.env`:

```
DATABASE_URL=postgresql://tradocraft:PASSWORD@db-host:PORT/tradocraft
POSTGRES_PASSWORD=unused
```

`POSTGRES_PASSWORD` is still required because the downloaded file checks it before the override applies. Its value is not used. Check the result with `docker compose config --services`: `db` must not be listed. Then continue with `docker compose up -d` and the checks in [[Install-with-Docker]]. The same rules apply for a real installation (`AUTH_MODE=oidc` and the rest of "Moving to a real installation").

This override was checked with `docker compose config` only, not against a live managed database.

## Connections

The services open up to about 31 connections together: API 20 plus 1 that listens for new helpdesk mail, portal server 5 (`PORTAL_DB_MAX_CONNECTIONS`), worker 5. Check the connection limit of your plan, and keep headroom for the provider's own use.

## Backups

[[Backup-and-Restore]] describes `scripts/backupctl`, which takes a physical backup with `pg_basebackup` and needs a role with the `REPLICATION` attribute. Managed services generally do not offer that, so it will not work. Use the provider's backups and point-in-time recovery, and test a restore with them.

The provider's backups do **not** include the file storage directory (uploaded files, import spreadsheets, mail attachments, raw e-mails). Back it up separately with the host, and keep database and file backups from the same time.

## Environments and clones

The environment tools (`scripts/envctl`) create databases with `createdb`, so they need a role with `CREATEDB`. Whether they work against a managed server has not been tested. Use a second database and a second stack by hand for a test environment until then.

## Common problems

| Symptom | Cause | Fix |
|---|---|---|
| "TLS upgrade required ... built without TLS support" | `sslmode=require` in a build without TLS | see "TLS" |
| Connection refused or times out | The machine's address is not allowed on the database | Add it to the provider's allowed addresses |
| Password authentication failed | Special characters in the URL | Percent-encode, or use letters and digits |
| `permission denied to create extension` | The role does not own the database | Create the database with `OWNER tradocraft`, or ask the provider to enable `unaccent` and `pg_trgm` |
| `too many connections` | Plan limit reached | Raise the plan limit or lower `PORTAL_DB_MAX_CONNECTIONS` |

More: [[Troubleshooting]].
