# Qodo review: apps/worker + apps/mcp + deploy + scripts

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `apps/worker`, `apps/mcp`, `deploy`, `scripts`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

## Findings

### A live alias does not prevent deletion

- Level: action_required · Correctness
- Location: `scripts/envctl:620-623`
- Status: open

`cmd_drop` only looks at the registry entry of the name it is given: kind not `live` and not `external`. It never checks whether another registry entry of kind `live` points at the same database on the same server. If a database that envctl created (for example a restore-drill clone) is later registered as live under a second name, `envctl drop <original name>` still reaches `dropdb` at `scripts/envctl:635`. The scenario needs an unusual promotion of a throwaway database, but the guard is cheap: refuse when any live entry has the same `database` and `server`.

### Backup checks can reach the live server

- Level: action_required · Correctness
- Location: `scripts/backupctl:507-508`
- Status: open

`cmd_verify` connects to the restored copy with `-h <private socket dir> -p 5432`, but it does not clear inherited libpq variables. libpq gives `PGHOSTADDR` priority over a socket path in `host`, so with `PGHOSTADDR` exported for the source server, `psql`, `pg_dump` and `pg_amcheck` connect over TCP to that address instead of the copy. Verification would then read the live server and report the backup as good, and `--amcheck --install-missing` (`scripts/backupctl:532`) could create the `amcheck` extension there. Unsetting `PGHOSTADDR`, `PGSERVICE` and similar variables before the checks would close this.

### Clones can fetch real mailbox mail

- Level: action_required · Security
- Location: `scripts/envctl:285-287`
- Status: open

`start_process` removes only `SMTP_HOST` and `SMTP_PASSWORD` from the inherited environment. `IMAP_*` and `ALLOW_INBOUND_MAIL_IN_NON_LIVE` pass through, and the worker polls the `IMAP_*` mailbox in a non-live environment when that opt-in is set (`apps/worker/src/main.rs:154-178`, `crates/core/src/environment.rs:138`). Both variables have to be exported in the operator's shell, but the comment at `scripts/envctl:285` promises a clone never inherits a mailbox, and the credential scrub disables the copied mailbox rows for the same reason. The launch should also unset `IMAP_*` and the opt-in.

### Clones can mix data across servers

- Level: action_required · Correctness
- Location: `scripts/envctl:505-506`
- Status: open

When the source is a registered environment, `cmd_clone` takes its database name but does not call `check_server` for it, unlike `start` and `drop` (`scripts/envctl:317`, `scripts/envctl:625`). With `DATABASE_URL` pointing at another server that has a database of the same name, the dump comes from that server while payload files are copied from the registered environment's directory (`scripts/envctl:529-531`). Keys that do not exist there make the clone fail at `scripts/envctl:545-546`, but matching keys (for example a server restored from the same backup) produce a silently mixed clone.

### One company can stall another's inbox

- Level: action_required · Correctness
- Location: `apps/worker/src/main.rs:266-267`
- Status: open

The environment-backed `IMAP_*` mailbox is polled only when `active.is_empty()`, and `load_active` returns active mailboxes of every company (`crates/helpdesk/src/mailboxes.rs:539-547`). The fallback mailbox belongs to one company (`HELPDESK_COMPANY_ID`, `apps/worker/src/main.rs:176`), so as soon as any other company activates its own helpdesk mailbox, the fallback stops fetching. This contradicts `docs/wiki/Mail-and-Mailboxes.md:13` ("A company without mailboxes keeps using the worker's ... `IMAP_*` variables"). The check should look only for active mailboxes of the fallback's company.

### Restore drills can open live data

- Level: action_required · Reliability
- Location: `scripts/backupctl:495-497`
- Status: open

`ensure_conf` keeps any `postgresql.conf` that was inside the backed-up data directory, and neither the verify start (`scripts/backupctl:495-497`) nor the `restore --start` drill (`scripts/backupctl:602-604`) passes `-c data_directory=...`. PostgreSQL uses a `data_directory` set in the configuration file over the `-D` directory, so a source that set an absolute `data_directory` there would make the drill start on that path if it exists on the drill host. The lock file stops this while the source server is running, and packaged servers keep `postgresql.conf` outside the data directory, so the exposure is narrow; pinning `data_directory` on the command line removes it.

### Unread backups can pass verification

- Level: action_required · Reliability
- Location: `scripts/backupctl:524-525`
- Status: fixed (02759cc)

The database list for the full read is produced inside `for d in $(q ...)`. `set -e` does not stop the script when a command substitution in a `for` word list fails, so a failing query yields an empty loop, `ok` stays 1 and the backup is recorded as verified without a single `pg_dump`. Earlier queries against the same server make this unlikely, but the list should be read into a variable with its exit status checked, and an empty list treated as a failure.

### A failed build leaves the API spec file empty

- Level: remediation_recommended · Reliability
- Location: `scripts/generate-api-client.sh:5`
- Status: open

The redirect `> api/openapi.json` truncates the checked-in spec before `cargo run` starts. If compilation or the `openapi` subcommand fails, `set -e` stops the script and the file stays empty or partial. It is a developer script and git can restore the file, but writing to a temporary file and moving it into place on success avoids the broken state.

### Backup database password can land in shell history

- Level: informational · Security
- Location: `scripts/backupctl:90`
- Status: open

`--database-url URL` takes the full URL, password included, as a command-line argument, so it is visible in the process list and shell history while `backupctl` runs. The header (`scripts/backupctl:9`) says passwords are never put on a command line, and the drill hint at `scripts/backupctl:608` even prints an `envctl --database-url` command with a password placeholder. The same option exists in `scripts/envctl:79`. Either document that the option is for password-less URLs, or point to the environment variable and config file instead.

### Clone database password visible in process list

- Level: remediation_recommended · Security
- Location: `scripts/envctl:285-287`
- Status: open

`DATABASE_URL=$(url_for_db "$db")` carries the original user and password and is passed as an argument to `env`, so the password is in the `env` process's command line until it `exec`s the API or worker. The window is short, but it contradicts the header at `scripts/envctl:107`. Exporting the variables in a subshell before `exec`, as `migrate_target` does with a prefix assignment (`scripts/envctl:464`), keeps them out of argv.

### Concurrent starts can duplicate workers

- Level: remediation_recommended · Reliability
- Location: `scripts/envctl:337-340`
- Status: open

The start lock is released at `scripts/envctl:338` before the worker PID is checked and the worker is launched. Two `start --worker` calls for the same environment can both see no running worker, both start one, and only the last PID is recorded, so `stop` leaves the other running. Moving the lock release after the worker block fixes this.

### Default installs can fail to launch

- Level: remediation_recommended · Correctness
- Location: `deploy/windows/DemoSetup.iss:5`
- Status: open

The installer defaults to `{localappdata}\Programs\TradoCraft Demo`, and the launcher rejects any install path with non-ASCII characters (`deploy/windows/DemoLauncher.cs:90-92`). A user whose profile name has, for example, an accented letter completes setup with the defaults and gets a shortcut that fails immediately. The installer should check the chosen directory (or default to an ASCII path) before installing.

### Release pulls can change shipped code

- Level: remediation_recommended · Security
- Location: `deploy/docker-compose.release.yml:35`
- Status: open

The backend and web images are referenced by version tag only, while the PostgreSQL image is pinned by digest. The release workflow can be re-run for an existing tag through `workflow_dispatch` (`.github/workflows/release.yml:7-12`), which would push a new image under the same version. Images are cosign-signed, but the Compose file does not verify that. The file is meant for local evaluation, so the impact is limited; publishing the digests with each release would let users pin them.

### Smoke tests reject default-port URLs

- Level: remediation_recommended · Reliability
- Location: `scripts/tutorial-env-smoke-test.sh:66-68`
- Status: open

`PGPORT="${_hostport#*:}"` leaves the whole host name in `PGPORT` when the URL has no port, so `psql` fails on a valid `SMOKE_DATABASE_URL` such as `postgresql://user@host/db`. The same code is in `scripts/envctl-smoke-test.sh:72-73`. Only set `PGPORT` when `_hostport` contains a colon, as `scripts/envctl:131` does.

### Valid database names break drills

- Level: remediation_recommended · Correctness
- Location: `scripts/backupctl:525-527`
- Status: fixed (02759cc)

The database list is split on whitespace by `for d in $(...)`, so a database name with a space becomes several dump targets. If those names also exist, verification can pass without reading the database at all: with databases `a`, `b` and `a b`, the loop reads `a` and `b` twice, never reads `a b`, and still records `verify_result=ok` (`scripts/backupctl:546-548`). Otherwise the bogus names fail verification. The recorded application database is also put into a SQL literal unquoted (`scripts/backupctl:509`), so a name with an apostrophe breaks the existence check. Both are rare names, but reading the list line by line (as `protect_blobs` does at `scripts/backupctl:221`) and passing the name as a psql variable avoids it.

Resolution: the list is read one name per line, verification fails unless the number of databases read equals the number listed, and the application database name is quoted as a SQL literal. `scripts/backupctl-smoke-test.sh` now creates `a`, `b` and `a b` and checks that each is read once.

### Web rebuilds can change toolchains

- Level: remediation_recommended · Security
- Location: `deploy/Dockerfile.web:6`
- Status: open

The base images are pinned by digest, but Flutter is cloned by tag name (`--branch "$FLUTTER_VERSION"`) with no check of the resulting commit. If the upstream tag were moved, a rebuild with the same version would run different SDK code. Checking `git rev-parse HEAD` against a recorded commit hash would make the build as reproducible as the rest of the file.

### Web requests fail after API replacement

- Level: remediation_recommended · Reliability
- Location: `deploy/nginx.conf:13-14`
- Status: open

`proxy_pass http://api:8080/api/` uses a literal host name, which nginx resolves once at startup. If only the `api` container is recreated and gets a new address on the Compose network (it has no fixed IP in `deploy/docker-compose.release.yml`), the web container keeps sending requests to the old address until it is restarted. A `resolver 127.0.0.11` plus a variable in `proxy_pass`, or a fixed IP for `api`, avoids this.

### Zero delay overloads worker polling

- Level: remediation_recommended · Performance
- Location: `apps/worker/src/main.rs:149-152`
- Status: open

`POLL_SECONDS=0` parses as a zero duration and is used for both the import task's sleep and the main loop, so both run their database work back to back. The heartbeat reports `max(1)` seconds (`apps/worker/src/main.rs:194`), so the configured and reported intervals differ. It needs a misconfiguration, but rejecting 0 or clamping to at least 1 second is a one-line fix.

### Clean checkouts cannot build the app

- Level: action_required · Reliability
- Location: `deploy/Dockerfile.web:9-10`
- Status: dismissed (artifact of the partial tree: `app/` is tracked)

The `app/` Flutter tree is present in the full repository. The root `.dockerignore` excludes `app`, but `deploy/Dockerfile.web.dockerignore` is the per-Dockerfile ignore file that BuildKit uses for this build, and it explicitly includes `app/` (`deploy/Dockerfile.web.dockerignore:4-5`). The release workflow builds this Dockerfile from the repository root (`.github/workflows/release.yml:91-93`).

### Clone steps can use different servers

- Level: action_required · Correctness
- Location: `scripts/envctl:129-134`
- Status: fixed (11a6c75)

An inherited `PGPORT` stays in the environment of every child process; envctl does not unset it. The API and worker connect through sqlx (`apps/api/src/main.rs:55`, `apps/api/src/main.rs:78`), and sqlx-postgres 0.9.1 starts from `PGPORT` and only overrides it with the URL's port when one is given (`sqlx-postgres/src/options/mod.rs:68`, `sqlx-postgres/src/options/parse.rs:10-20`). So for a port in the URL's host part, the CLI tools, the migration and the API all reach the same port.

That does not cover a port given as a query parameter. sqlx also reads `host`, `hostaddr`, `port`, `dbname`, `user` and `password` from the query (`sqlx-postgres/src/options/parse.rs:69-87`), while `parse_pg_url` read only `sslmode` there. With `DATABASE_URL=postgresql://u:p@127.0.0.1/tradocraft?port=5433` and no `PGPORT`, the clone tools used port 5432, but `url_for_db` keeps the query, so the clone's migration ran on 5433. If that server has a database of the same name, the migration changes it instead of the clone.

Resolution: `parse_pg_url` exports those query settings for the CLI tools as well, a query `dbname` is the source database envctl refuses to touch, and `url_for_db` drops `dbname` from the clone's URL.

### Fresh databases cannot serve orders

- Level: action_required · Correctness
- Location: `apps/mcp/src/auth.rs:84-87`
- Status: dismissed (artifact of the partial tree: the migration is tracked)

`core.mcp_order_read_grants` is created by `migrations/20270222000001_mcp_order_read_grants.sql`, which is in the root `migrations/` directory outside the submitted scope. The API embeds that directory with `sqlx::migrate!("../../migrations")` (`apps/api/src/lib.rs:29`), and the MCP tests use the same migrator (`apps/mcp/src/tests.rs:22`).

### Order grants can cross issuer identities

- Level: action_required · Security
- Location: `apps/mcp/src/auth.rs:83-86`
- Status: dismissed (both spellings name the same issuer, and the token check already treats them as one)

The fallback only applies when there is no grant for the exact configured issuer and exactly one grant for the same issuer URL with or without a trailing slash, for the same resource, subject and client. Two identifiers that differ only by a trailing slash point at the same scheme, host and path, so they are the same identity provider, not two identities. The token's `iss` is accepted under the same normalization at `apps/mcp/src/auth.rs:59-64`, and grant rows are written by the operator (`apps/mcp/README.md:38`).

### Tutorial startup can use real data

- Level: remediation_recommended · Security
- Location: `scripts/tutorial-env:93-96`
- Status: dismissed (same rule as `envctl start`; destructive steps are guarded)

`tutorial-env` only drives `envctl`, which also starts any non-live entry, including registered external ones (`scripts/envctl:316`). Registering an existing database with `--kind test` or `--kind tutorial` is the operator saying it is not live, and the non-live outbound policy still applies to it. The only destructive step, `reset`, goes through `envctl drop`, which refuses external entries (`scripts/envctl:623`).
