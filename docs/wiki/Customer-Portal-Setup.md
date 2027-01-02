# Customer portal setup

**Purpose.** Put the customer portal on the internet without publishing the staff API.

## What the portal does for the customer

Customers sign in without a password: they ask for a link at their e-mail address, receive a single-use link that is valid 15 minutes, and exchange it for a session of at most 24 hours, which ends sooner after an hour without activity. On their profile page they can sign out everywhere, which ends their sessions on every device. The portal shows their own tickets (or all tickets of their customer, depending on the contact's scope), lets them open and answer tickets, follow their orders and repairs, and read the public knowledge base. They can also:

- add files to a ticket (JPEG, PNG, WebP or PDF). At most 30 files can wait on a ticket without being sent; a file that is never sent is removed after a day;
- confirm an order, and ask for a higher or lower priority on it (at most five open requests per order);
- announce a repair and add photos to it (up to 50 per repair);
- say whether a knowledge base article helped;
- change their language and form of address on the profile page.

They never see internal tickets, internal notes or internal states. Access is switched on per contact and checked on every request, so switching it off or deactivating the contact or customer ends the session at once. Details: [ADR 0014](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0014-contacts-calls-and-customer-portal.md) and [ADR 0050](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0050-portal-surface.md).

## What runs where

| Piece | Reachable from | Notes |
|---|---|---|
| `tradocraft-api` (staff API) | office network or VPN only | migrates the database; use `AUTH_MODE=oidc` |
| `tradocraft-worker` | nowhere (no listener) | sends the login e-mails |
| `tradocraft-portal-api` | the reverse proxy only | bind it to loopback or a private network |
| Reverse proxy (TLS) | the internet | serves the portal's files and forwards `/api/` |
| PostgreSQL | the three programs above | never published |

Do not publish the staff API "for the portal": the portal server exists so that you do not have to. It serves only the portal, the public knowledge base and satisfaction surveys; staff routes, `/docs` and the setup wizard are not in that process.

## Prerequisites

- A running installation ([[Install-with-Docker]]) with the staff API, the worker and PostgreSQL.
- The portal server and the staff API run the **same version** and use the **same database**. The portal server never migrates: start the API first.
- A public host name with a TLS certificate, for example `portal.example.com`.
- Working outgoing mail in the live environment: the worker needs `MAIL_TRANSPORT=smtp`, otherwise no login link arrives ([[Mail-and-Mailboxes]]).
- A Flutter toolchain to build the portal's web files (the portal is a separate build of the app).

## Steps

1. Set the company's portal address (`portal_url`), for example `https://portal.example.com`. There is no screen for it yet; set it in the database:

   ```sql
   UPDATE core.companies SET portal_url = 'https://portal.example.com' WHERE id = '<company id>';
   ```

   Use an `https` address without a query or fragment; `http` is only for a local test, because the links sign people in. Login links point there, and the portal server answers that browser origin. There is one portal per company. Without `portal_url` no login link is sent.
2. Build the portal with the public address of the portal server. Use the same host name, so the proxy can serve both:

   ```bash
   cd app
   flutter build web -t lib/portal/portal_main.dart \
     --dart-define=PORTAL_API_URL=https://portal.example.com \
     --dart-define=PORTAL_COMPANY_ID=<company id>
   ```

   Copy `build/web` to the proxy's document root.
3. Start the portal server next to the API:

   ```bash
   DATABASE_URL=postgresql://... \
   PORTAL_BIND_ADDR=127.0.0.1:8090 \
   PORTAL_TRUSTED_PROXIES=127.0.0.1 \
   tradocraft-portal-api
   ```

   `PORTAL_TRUSTED_PROXIES` is the address (or network, for example `172.16.0.0/12`) the proxy connects from. Leave it out and every customer counts as one client, so one busy customer locks out the rest. Set it to something a stranger can connect from and they can dodge the limits with a header. With Docker Compose the `portal-api` service of the repository's `docker-compose.yml` already has these variables as comments; add them to its `environment`.
4. Configure the reverse proxy. Caddy, as an example:

   ```
   portal.example.com {
       encode gzip
       header {
           Strict-Transport-Security "max-age=31536000"
           X-Content-Type-Options "nosniff"
           X-Frame-Options "DENY"
           Referrer-Policy "no-referrer"
           Content-Security-Policy "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'"
       }
       handle /api/* {
           reverse_proxy 127.0.0.1:8090
       }
       handle {
           root * /srv/portal
           try_files {path} /index.html    # /login#token=... and /csat#token=... are app routes
           file_server
       }
   }
   ```

   The proxy must **append** the connecting address to `X-Forwarded-For` (Caddy and nginx's `$proxy_add_x_forwarded_for` do) and must be the only way to reach port 8090. Try the content security policy in the browser console before relying on it: a Flutter renderer that loads fonts or CanvasKit from a CDN needs those hosts added, or build with `--no-web-resources-cdn`.
5. Give the customer's contacts portal access on the contact. A contact needs an e-mail address to receive the link.

## Settings of the portal server

| Variable | Default | Meaning |
|---|---|---|
| `PORTAL_BIND_ADDR` | `127.0.0.1:8090` | where it listens |
| `PORTAL_DATABASE_URL` | `DATABASE_URL` | its own connection string; sign in as the portal role (below) |
| `PORTAL_DB_MAX_CONNECTIONS` | `5` | database connections it may hold |
| `PORTAL_ALLOWED_ORIGINS` | the companies' `portal_url` | browser origins that are answered (CORS) |
| `PORTAL_RATE_PER_MINUTE` | `300` | requests a minute per client address; `0` = off |
| `PORTAL_LOGIN_RATE_PER_MINUTE` | `10` | login attempts a minute per client address; `0` = off |
| `PORTAL_TRUSTED_PROXIES` | none | proxies whose `X-Forwarded-For` is believed |
| `PORTAL_REQUEST_TIMEOUT_SECONDS` | `30` | deadline per request |

The origins are read at start. After you change a company's `portal_url`, restart the portal server (unless `PORTAL_ALLOWED_ORIGINS` is set). The staff API has its own list, `CORS_ALLOWED_ORIGINS`; see [[Configuration-Reference]].

## Verify

```bash
curl -s  https://portal.example.com/api/v1/portal/tickets          # 401 unauthorized
curl -si https://portal.example.com/api/v1/customers | head -1    # 404: no staff route
curl -si https://portal.example.com/docs | head -1                # 404 from the portal server (or the app's index.html from the proxy)
for i in $(seq 12); do curl -s -o /dev/null -w '%{http_code}\n' -X POST \
  -H 'content-type: application/json' -d '{"company_id":"<company id>","email":"x@example.com"}' \
  https://portal.example.com/api/v1/portal/login-links; done      # 202 ten times, then 429
```

From outside the office network, the staff API's host name must not answer at all. The portal server also answers `GET /health` (prints `ok`) for a health check.

Then request a real login link for a contact with portal access. The mail arrives only if the worker sends real mail; in a test environment it is written to a file instead ([[Environments-and-Testing]]).

## Security notes

- The session token is kept in the browser's local storage, so the portal's host name must serve nothing but the portal.
- The request for a login link answers `202` for everybody, so nobody can find out which addresses are customers. At most one link a minute is sent per person.
- Limits are per process and held in memory. Several portal servers behind a balancer each count on their own, and a restart forgets the counts.
- The portal server has its own small database pool and should sign in as its own PostgreSQL role, which may touch only the tables the portal uses. Create it once with `CREATE ROLE tradocraft_portal LOGIN PASSWORD '...'`, restart the API (it grants the role its rights after every migration), and point `PORTAL_DATABASE_URL` at it. With Docker Compose, set `PORTAL_DATABASE_URL` in `.env` and recreate the container with `docker compose up -d portal-api`: `docker compose restart` keeps the old environment. Without it the portal server connects as the owner and warns at start. See the [runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/customer-portal.md) and [ADR 0110](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0110-portal-database-role.md).

## Common problems

| Symptom | Cause and fix |
|---|---|
| The portal server stops at start with "no portal origin is known" | No company has a `portal_url` and `PORTAL_ALLOWED_ORIGINS` is empty. Set one of them. |
| It stops with an error about `portal_url` or a missing table | The database was not migrated. Start the API (same version) first. |
| It stops with "has no rights on the portal tables" | The portal role exists but the API has not granted it anything. Restart the API (or run `tradocraft-api migrate`); set `PORTAL_DB_ROLE` on the API if the role has another name. |
| A portal page fails and the log says "permission denied for table ..." | The API and the portal server run different versions, or the API has not restarted since the upgrade. Restart the API, then the portal server. |
| The portal shows a network error and the browser console mentions CORS | The page is served from an origin that is not the company's `portal_url`. Fix the address or set `PORTAL_ALLOWED_ORIGINS`, then restart the portal server. |
| Customers get "too many requests" together | `PORTAL_TRUSTED_PROXIES` does not match the address the proxy connects from. The log line `rate limit reached client=...` then shows the proxy's address instead of a customer's. |
| No login link arrives | The company has no `portal_url`, the contact has no portal access, or the worker does not send real mail (`MAIL_TRANSPORT=smtp`). See [[Troubleshooting]]. |

Related: [[Users-Roles-and-Modules]], [[Backup-and-Restore]] (the portal server shares the file storage directory), [[Integrator-Guide]].
