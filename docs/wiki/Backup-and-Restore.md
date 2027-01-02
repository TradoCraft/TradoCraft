# Backup and restore

**Purpose.** Take daily backups, keep them by a retention rule, prove they can be restored, and restore after a disaster. The tool is `scripts/backupctl` ([ADR 0056](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0056-backup-and-restore.md), [runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/backup-and-restore.md)).

## What is backed up

`backupctl` takes a physical backup (`pg_basebackup`) of the **whole PostgreSQL server**: every database, the roles and their password hashes. It also archives the **file storage directory** (`FILE_STORAGE_DIR`, default `data/files`) into the same backup as `files.tar.gz`. Uploaded files, import spreadsheets, mail attachments and raw e-mails live there, as files on disk, not in the database.

| Item | In the backup? |
|---|---|
| All PostgreSQL databases and roles | yes |
| File storage (`FILE_STORAGE_DIR`) | yes, and `backupctl` refuses to run when that directory does not exist |
| `docker-compose.yml` and the `.env` with the API and worker settings (`POSTGRES_PASSWORD`, `OIDC_*`, `SMTP_*`, mailbox secrets, `TEMPLATE_DIR`...) | **no** - back them up with the host |
| Your copy of the document templates ([[Document-Templates]]) | **no** |
| `postgresql.conf` and `pg_hba.conf` of a packaged PostgreSQL (in `/etc`) | **no** - back them up with the host |
| The mail outbox folder of non-live environments | no (not needed) |

The default rule:

| | Default |
|---|---|
| Frequency | one backup a day (cron or systemd timer) |
| Kept | the newest backup of each of the last 7 days, 4 weeks and 6 months (about 17 backups); the newest backup is always kept |
| Verified | every week, and always before a restore |
| Data lost after a disaster | up to one day (the time since the last backup) |

## Prerequisites

- bash, `tar`, `gzip`, `sha256sum`, GNU `date` and the PostgreSQL client programs.
- For `verify` and `restore`: the server programs `pg_ctl`, `postgres` and `pg_verifybackup` of the **same major version** as the server, in `PATH`, in `/usr/lib/postgresql/<major>/bin` or in `BACKUP_PG_BIN`.
- A PostgreSQL user with the `REPLICATION` attribute (a superuser has it), and a `pg_hba.conf` line that allows it a replication connection from the backup host, for example `host replication tradocraft 10.0.0.5/32 scram-sha-256`. With Docker Compose use `BACKUP_EXEC` instead (below).
- A dedicated non-root user that owns `BACKUP_DIR`. `verify` cannot run as root because PostgreSQL refuses to.
- `BACKUP_DIR` on another disk than the database, and free space in `$TMPDIR` for one unpacked copy when verifying.

## Set up

Put the settings in the environment or in a config file (`--config FILE`, `$BACKUPCTL_CONFIG`, `./.env`; the file is read for the known keys only and never executed):

```bash
BACKUP_DIR=/srv/tradocraft-backups
DATABASE_URL=postgresql://tradocraft:PASSWORD@db-host:5432/tradocraft
FILE_STORAGE_DIR=/srv/tradocraft/files
# BACKUP_KEEP_DAILY=7  BACKUP_KEEP_WEEKLY=4  BACKUP_KEEP_MONTHLY=6
```

The database in `DATABASE_URL` is the application database: its latest migration is recorded and checked when you verify.

### Docker Compose

`BACKUP_EXEC` runs `pg_basebackup` and `psql` inside the database container over its local socket, so no replication port or `pg_hba.conf` change is needed. Only the user and database name are taken from `DATABASE_URL`.

The Compose files keep uploaded files in the `filestorage` volume, which `backupctl` cannot read from the
host. Copy them out and back up while the API, portal server and worker are stopped, so that no file is
added between the copy and the database backup. Save this as a script, for example
`/srv/tradocraft/backup.sh`, and run it every night; the services are down while it runs, and the `trap`
starts them again also when a step fails:

```bash
#!/usr/bin/env bash
set -euo pipefail
cd /srv/tradocraft          # the directory with docker-compose.yml
copy=/srv/tradocraft-files-copy
trap 'rm -rf "$copy"; docker compose start api portal-api worker' EXIT
docker compose stop api portal-api worker
rm -rf "$copy"
docker compose cp api:/var/lib/tradocraft/files "$copy"
BACKUP_DIR=/srv/tradocraft-backups FILE_STORAGE_DIR="$copy" BACKUP_EXEC="docker compose exec -T db" \
  DATABASE_URL=postgresql://tradocraft@db/tradocraft scripts/backupctl backup
```

To verify or restore without installing PostgreSQL on the host, run `backupctl` in the same image as the server. Use your own non-root user id, the one that owns the backups:

```bash
docker run --rm --user "$(id -u):$(id -g)" -e BACKUP_DIR=/backups -e BACKUPCTL_CONFIG=/dev/null \
  -v /srv/tradocraft-backups:/backups -v "$PWD/scripts:/scripts:ro" \
  postgres:19.0-trixie /scripts/backupctl verify latest
```

## Daily backup and weekly verification

```bash
scripts/backupctl backup            # backup, then prune by the retention rule
scripts/backupctl list              # id, size, migration, last verification, retention
scripts/backupctl verify latest     # restore into a throwaway directory and check it
scripts/backupctl prune --dry-run   # what the retention rule would remove
```

With Docker Compose, schedule the script above instead of `backupctl backup`. Cron, as the backup user. `MAILTO` mails the output of a failed run, so make sure the host can deliver mail:

```cron
MAILTO=ops@example.com
BACKUPCTL_CONFIG=/srv/tradocraft/backup.env
# 02:17 every night; verify on Sundays at 04:43
17 2 * * *  /srv/tradocraft/scripts/backupctl backup >/dev/null
43 4 * * 0  /srv/tradocraft/scripts/backupctl verify latest >/dev/null
```

Both commands exit non-zero on failure, so the same lines work with a systemd timer and `OnFailure=`.

A backup is a folder in `BACKUP_DIR` named by its UTC time (for example `20261206T021700Z`) with `base.tar.gz`, `files.tar.gz` and `backup.info`.

### What verify checks

1. The SHA-256 of the archives match the ones recorded when the backup was taken (damage on disk or in a copy), including `files.tar.gz`.
2. `pg_verifybackup`: every file matches the backup manifest and the WAL is complete.
3. PostgreSQL starts on the copy and replays that WAL. The copy has no network listener, a private socket and archiving off.
4. The application database exists, its latest migration matches the recorded one, and no migration failed.
5. Every row of every database can be read (`pg_dump` to `/dev/null`).
6. With `--amcheck`: tables and indexes are consistent (`pg_amcheck --heapallindexed`; slower).

It prints the number of companies and users and the last worker heartbeat in the backup, and records `ok` or `failed` in `backup.info`.

## Off-site copies

A backup on the same machine does not survive losing the machine. Copy `BACKUP_DIR` elsewhere after the nightly backup (for example `rsync -a --delete /srv/tradocraft-backups/ backup-host:/srv/tradocraft-backups/`, restic or rclone). A backup holds all business data, all files and the password hashes, so encrypt it wherever it is not on your own disk.

## Restore drill

Do this once after setting up backups and then every few months. It brings a backup up next to live and opens it in the app as a test environment, without any risk of sending mail.

```bash
scripts/backupctl restore latest /srv/restore-drill --files-target /srv/restore-drill-files --start --port 55432
# The copy runs on 127.0.0.1:55432 with the same users and passwords as the source.
# --database-url takes no password: envctl reads it from ~/.pgpass (or PGPASSWORD).
FILE_STORAGE_DIR=/srv/restore-drill-files scripts/envctl \
  --database-url postgresql://tradocraft@127.0.0.1:55432/postgres \
  clone tradocraft restore_drill --kind test
# In the app: add the printed address as an environment (yellow "TEST" strip), sign in, and check
# recent quotations, orders, tickets and that attachments and photos open.
scripts/envctl --database-url postgresql://tradocraft@127.0.0.1:55432/postgres drop restore_drill
/usr/lib/postgresql/16/bin/pg_ctl -D /srv/restore-drill stop && rm -rf /srv/restore-drill /srv/restore-drill-files
```

`restore` needs `--files-target` whenever the backup contains `files.tar.gz`, and the folder must be new or empty. `envctl clone` copies the files its records refer to from `FILE_STORAGE_DIR`, so point that at the restored files. The clone is a `test` environment: mail goes to files, the mailbox is not polled and portal links and sessions are removed ([[Environments-and-Testing]]). Never point the live API or worker at a drill copy.

## Restore after a disaster

Use this when the database is lost or damaged, or when you must go back to the state of a backup. Everything entered after that backup is lost, so tell the users which moment they get back (the backup's time, and the last worker heartbeat that `verify` prints).

1. **Stop everything that writes:** the API, the portal server and the worker (`docker compose stop api portal-api worker`).
2. **Choose and verify the backup:** `scripts/backupctl list`, then `scripts/backupctl verify <ID>`. If it fails, take the next older one.
3. **Stop PostgreSQL and keep the old data directory.** Do not delete it until the restore works.
   - Packaged server: `systemctl stop postgresql`, then `mv /var/lib/postgresql/16/main /var/lib/postgresql/16/main.broken`.
   - Docker Compose: `docker compose stop db`, copy both volumes out
     (`docker run --rm -v tradocraft_pgdata:/from -v /srv/pgdata-broken:/to debian cp -a /from/. /to/`, and the
     same with `tradocraft_filestorage` and `/srv/files-broken`), then remove the containers and the volumes
     (`docker compose rm -sf db api portal-api worker && docker volume rm tradocraft_pgdata tradocraft_filestorage`).
     The volume names are `<project>_pgdata` and `<project>_filestorage`; see `docker volume ls`.
   - Packaged server: move the old file storage directory aside as well.
4. **Restore into the empty locations**, database and files together:
   - Packaged server, as the postgres user: `sudo -u postgres BACKUP_DIR=/srv/tradocraft-backups scripts/backupctl restore <ID> /var/lib/postgresql/16/main --files-target /srv/tradocraft/files`. The configuration in `/etc/postgresql` stays as it was.
   - Docker Compose: restore into both volumes as the image's postgres user (it has the same user id as the application, so the application can use the restored files):

     ```bash
     docker compose run --rm --no-deps --entrypoint true api   # creates the empty file volume
     docker compose run --rm --no-deps --user postgres -e BACKUP_DIR=/backups -e BACKUPCTL_CONFIG=/dev/null \
       -v /srv/tradocraft-backups:/backups -v "$PWD/scripts:/scripts:ro" \
       -v tradocraft_filestorage:/var/lib/tradocraft/files --entrypoint /scripts/backupctl \
       db restore <ID> /var/lib/postgresql/19/docker --files-target /var/lib/tradocraft/files
     ```

     The postgres user must be able to read the backups (for example `chmod -R o+rX` for the duration, or `chown 999` on a copy).
5. **Start PostgreSQL** (`systemctl start postgresql` or `docker compose up -d db`). It replays the backup's WAL; the log shows `database system is ready to accept connections`.
   Was the backup taken with version 0.8.0 or older, and do you start a newer version on it? Then move the restored files first: "Moving the uploaded files" in [[Upgrading-and-Verifying-Releases]]. This also applies to a restore drill, before `envctl clone`. In a drill, use the command for an installation without Docker, as the user that ran the restore and with `FILE_STORAGE_DIR` set to the folder of the drill (for example `export FILE_STORAGE_DIR=/srv/restore-drill-files`). Do not use the Docker Compose form there: it moves the files of the running installation.
6. **Start the API and the portal server, not the worker yet.** The API applies newer migrations at boot if the code is newer than the backup. Check recent records and that attachments open.
7. **Decide about queued mail.** Mail that was waiting in the backup is sent again when the worker starts, even though live may already have sent it after the backup was taken. List it:

   ```sql
   SELECT 'system' AS kind, id, to_address AS recipient, subject, created_at
     FROM core.mail_outbox WHERE delivery = 'queued'
   UNION ALL
   SELECT 'ticket', id, array_to_string(to_addresses, ', '), subject, created_at
     FROM helpdesk.articles WHERE delivery = 'queued'
   ORDER BY created_at;
   ```

   If it was most likely sent already (the backup is more than a few minutes older than the failure), cancel it the way a clone does:

   ```sql
   UPDATE core.mail_outbox  SET delivery = 'failed', delivery_error = 'cancelled: restore' WHERE delivery = 'queued';
   UPDATE helpdesk.articles SET delivery = 'failed', delivery_error = 'cancelled: restore' WHERE delivery = 'queued';
   ```

8. **Start the worker.** It records the gap since the last heartbeat in the backup as an outage and mails the administrators. That is expected after a restore.
9. **Take a new backup** (`scripts/backupctl backup`), then delete the old data directories once you are sure.

## Common problems

| Message or symptom | Cause and fix |
|---|---|
| `file storage ... is unavailable` | `FILE_STORAGE_DIR` does not exist where `backupctl` runs. Fix the path; for an intentionally empty store create an empty directory. |
| `must be superuser or replication role` or `no pg_hba.conf entry for replication connection` | See Prerequisites. With Docker Compose use `BACKUP_EXEC`. |
| `requested WAL segment ... has already been removed` | The server recycled WAL during the backup. Raise `wal_keep_size` (for example `ALTER SYSTEM SET wal_keep_size = '1GB'; SELECT pg_reload_conf();`) and run again. Nothing was kept from the failed run. |
| `no PostgreSQL 16 server programs ... found` | Install the server package of that version (only the programs are needed), set `BACKUP_PG_BIN`, or use the Docker command above. |
| `another backupctl backup or prune is running` | A previous run holds `BACKUP_DIR/.lock`. Wait; it is released when the process exits. |
| `restore requires --files-target DIR for filesystem payloads` | The backup contains `files.tar.gz`. Give a new or empty folder. |
| `PostgreSQL refuses to run as root` | Run `verify` and `restore --start` as a non-root user. |
| After a PostgreSQL major upgrade | Take a new backup at once. Older backups need the old version's programs to verify or restore (`BACKUP_PG_BIN`). |

`scripts/backupctl-smoke-test.sh` checks the tool end to end against a throwaway server. Related: [[Requirements-and-Sizing]], [[Upgrading-and-Verifying-Releases]], [[Integrator-Guide]].
