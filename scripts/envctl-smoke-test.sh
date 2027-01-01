#!/usr/bin/env bash
# Smoke test for scripts/envctl (ADR 0048): clone a database, boot the clone, check kind and name,
# scrubbed credentials, disabled outbound mail/IMAP, isolation from the source, anonymize, drop.
#
# Needs a built API and worker (cargo build -p tradocraft-api -p tradocraft-worker) and
# psql/pg_dump/pg_restore/curl/jq. PostgreSQL comes from one of:
#   SMOKE_DATABASE_URL  an existing server (a superuser-like URL, e.g. postgresql://u:p@host:5432/postgres)
#   Docker              otherwise a throwaway postgres:16 container on SMOKE_PG_PORT (default 55441)
# shellcheck disable=SC2015  # pass never fails, so A && pass || fail is safe here
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENVCTL="$ROOT/scripts/envctl"
WORK="$(mktemp -d)"
CONTAINER="tradocraft-envctl-smoke-$$-$RANDOM"
CID=""
FAILS=0

pass() { echo "PASS: $*"; }
fail() { echo "FAIL: $*" >&2; FAILS=$((FAILS + 1)); }
check() { # check "description" command...
  local d="$1"; shift
  if "$@" >/dev/null 2>&1; then pass "$d"; else fail "$d"; fi
}

export ENVCTL_DIR="$WORK/envs"
export ENVCTL_CONFIG=/dev/null

cleanup() {
  # Drop every environment this run created (database, instance, directory); fall back to a plain
  # stop when drop refuses. Runs after early failures too, also against SMOKE_DATABASE_URL.
  local f n
  if [[ -d "$ENVCTL_DIR/registry" && -n "${DATABASE_URL:-}" ]]; then
    for f in "$ENVCTL_DIR"/registry/*.env; do
      [[ -e "$f" ]] || continue
      n="$(basename "$f" .env)"
      "$ENVCTL" drop "$n" --yes >/dev/null 2>&1 || "$ENVCTL" stop "$n" >/dev/null 2>&1 || true
    done
  fi
  if [[ -n "$CID" ]]; then docker rm -f "$CID" >/dev/null 2>&1 || true; fi
  rm -rf "$WORK"
}
trap cleanup EXIT

if [[ -n "${SMOKE_DATABASE_URL:-}" ]]; then
  export DATABASE_URL="$SMOKE_DATABASE_URL"
else
  PORT="${SMOKE_PG_PORT:-55441}"
  CID="$(docker run -d --name "$CONTAINER" -e POSTGRES_PASSWORD=smoke -p "127.0.0.1:$PORT:5432" \
    postgres:16 -c max_connections=300)"
  export DATABASE_URL="postgresql://postgres:smoke@127.0.0.1:$PORT/postgres"
  for _ in $(seq 1 60); do
    PGPASSWORD=smoke psql -h 127.0.0.1 -p "$PORT" -U postgres -d postgres -c 'select 1' >/dev/null 2>&1 && break
    sleep 1
  done
fi

export ENVCTL_PORT_MIN="${SMOKE_API_PORT_MIN:-18100}"
export ENVCTL_PORT_MAX="${SMOKE_API_PORT_MAX:-18150}"
# Credentials of a "real" mailbox and SMTP server in the shell: they must never be used.
export IMAP_HOST=imap.invalid IMAP_USER=real IMAP_PASSWORD=real SMTP_HOST=smtp.invalid MAIL_TRANSPORT=smtp
export AUTH_MODE=dev

# Parse the connection once for psql helpers (no password on the command line).
# Connection settings for the psql helpers, assigned as plain data (no eval, no command line).
_rest="${DATABASE_URL#*://}"
_rest="${_rest%%\?*}"
_userinfo=""
[[ "$_rest" == *@* ]] && _userinfo="${_rest%@*}"
_hostport="${_rest##*@}"
_hostport="${_hostport%%/*}"
[[ -n "$_userinfo" ]] && export PGUSER="${_userinfo%%:*}"
[[ "$_userinfo" == *:* ]] && export PGPASSWORD="${_userinfo#*:}"
[[ -n "${_hostport%%:*}" ]] && export PGHOST="${_hostport%%:*}"
# Only a URL with a port sets one (postgresql://user@host/db uses the default port).
[[ "$_hostport" == *:* ]] && export PGPORT="${_hostport#*:}"
q() { psql -X -q -t -A -v ON_ERROR_STOP=1 -d "$1" -c "$2"; }

echo "== source: an empty environment with the development seed =="
"$ENVCTL" create-empty smoke_src --kind test --seed >/dev/null
q smoke_src "UPDATE core.users SET oidc_subject = 'live-subject-1' WHERE email = 'admin@example.com'"
q smoke_src "
  WITH c AS (INSERT INTO crm.customers (id, code, name, email, phone)
             VALUES (gen_random_uuid(), 'SMOKE1', 'Smoke Customer', 'real.person@customer.com', '+32 475 11 22 33')
             RETURNING id),
       k AS (INSERT INTO crm.contacts (id, customer_id, last_name, portal_access)
             SELECT gen_random_uuid(), id, 'Person', true FROM c RETURNING id, customer_id)
  INSERT INTO crm.contact_emails (id, contact_id, email, is_primary)
  SELECT gen_random_uuid(), id, 'real.person@customer.com', true FROM k"
q smoke_src "
  INSERT INTO portal.login_links (id, contact_id, company_id, token_hash, expires_at)
  SELECT gen_random_uuid(), k.id, (SELECT id FROM core.companies LIMIT 1), '\\xdeadbeef', now() + interval '1 day'
    FROM crm.contacts k LIMIT 1"
q smoke_src "
  INSERT INTO core.mail_outbox (id, company_id, to_address, subject, body)
  SELECT gen_random_uuid(), id, 'real.person@customer.com', 'queued in live', 'hello' FROM core.companies LIMIT 1"
q smoke_src "
  INSERT INTO crm.contact_phones (id, contact_id, number, normalized)
  SELECT gen_random_uuid(), id, '0475/11.22.33', '32475112233' FROM crm.contacts LIMIT 1"
q smoke_src "
  INSERT INTO core.mail_outbox (id, company_id, to_address, subject, body, delivery, sent_at)
  SELECT gen_random_uuid(), id, 'real.person@customer.com', 'login', 'open https://x.test/login#token=SECRETTOKEN123 now', 'sent', now()
    FROM core.companies LIMIT 1"
mkdir -p "$ENVCTL_DIR/envs/smoke_src/files/00/01"
printf 'clone payload' >"$ENVCTL_DIR/envs/smoke_src/files/00/01/01234567-89ab-7000-8000-000000000001"
q smoke_src "INSERT INTO core.files (id, company_id, filename, content_type, size_bytes, storage_key)
  SELECT gen_random_uuid(), id, 'fixture.jpg', 'image/jpeg', 13, '01234567-89ab-7000-8000-000000000001'
  FROM core.companies LIMIT 1"
# A bank movement that was booked: the statement and the posted entry both name who paid.
q smoke_src "
DO \$\$
DECLARE
  c uuid := (SELECT id FROM core.companies LIMIT 1);
  u uuid := (SELECT id FROM core.users WHERE email = 'admin@example.com');
  acc uuid := gen_random_uuid(); jnl uuid := gen_random_uuid(); yr uuid := gen_random_uuid();
  per uuid := gen_random_uuid(); ent uuid := gen_random_uuid(); lin uuid := gen_random_uuid();
  ban uuid := gen_random_uuid(); sta uuid := gen_random_uuid(); mov uuid := gen_random_uuid();
BEGIN
  INSERT INTO accounting.accounts (id, company_id, code, name, kind) VALUES (acc, c, 'SMOKE', 'Bank', 'asset');
  INSERT INTO accounting.journals (id, company_id, code, name, kind, default_account_id)
    VALUES (jnl, c, 'SMOKE', 'Bank', 'bank', acc);
  INSERT INTO accounting.fiscal_years (id, company_id, name, start_date, end_date)
    VALUES (yr, c, 'SMOKE', '1999-01-01', '1999-12-31');
  INSERT INTO accounting.fiscal_periods (id, company_id, fiscal_year_id, number, start_date, end_date)
    VALUES (per, c, yr, 1, '1999-01-01', '1999-12-31');
  INSERT INTO accounting.journal_entries (id, company_id, journal_id, entry_date, reference, memo, source_type, source_id, created_by)
    VALUES (ent, c, jnl, '1999-01-02', 'Real Payer 12', 'Real Payer - for the operation', 'bank_statement_line', mov, u);
  INSERT INTO accounting.journal_lines (id, company_id, entry_id, line_no, account_id, label, debit, credit)
    VALUES (lin, c, ent, 1, acc, 'Real Payer - for the operation', 5, 0),
           (gen_random_uuid(), c, ent, 2, acc, 'Real Payer - for the operation', 0, 5);
  UPDATE accounting.journal_entries SET status = 'posted', number = 'SMOKE/1', period_id = per, posted_at = now()
   WHERE id = ent;
  INSERT INTO finance.bank_accounts (id, company_id, iban, currency, journal_id)
    VALUES (ban, c, 'BE68539007547034', 'EUR', jnl);
  INSERT INTO finance.bank_statements (id, company_id, bank_account_id, format, opening_date, opening_balance,
      statement_date, closing_balance, file_name, fingerprint, imported_by)
    VALUES (sta, c, ban, 'coda', '1999-01-01', 0, '1999-01-02', 5, 'Real Payer.cod', 'x', u);
  INSERT INTO finance.bank_statement_lines (id, company_id, statement_id, position, booking_date, amount,
      bank_reference, counterparty_name, counterparty_account, reference, communication, details, resolution, ledger_line_id)
    VALUES (mov, c, sta, 1, '1999-01-02', 5, 'Real Payer 12', 'Real Payer', 'NL91ABNA0417164300', '090933755493',
      'Real Payer - for the operation', jsonb_build_array(jsonb_build_object('amount', '5', 'name', 'Real Payer',
        'account', 'NL91ABNA0417164300', 'reference', '', 'communication', 'for the operation')), 'booked', lin);
  INSERT INTO accounting.exports (id, company_id, number, format, entries, lines, total, content, created_by)
    VALUES (gen_random_uuid(), c, 1, 'csv', 1, 2, 5, 'SMOKE/1;Real Payer - for the operation;5', u);
END \$\$"
bank_text() { # what a database keeps of who paid
  q "$1" "SELECT count(*) FROM (
    SELECT l::text AS t FROM finance.bank_statement_lines l UNION ALL SELECT s::text FROM finance.bank_statements s
    UNION ALL SELECT e::text FROM accounting.journal_entries e UNION ALL SELECT j::text FROM accounting.journal_lines j
    UNION ALL SELECT o::text FROM accounting.exports o) x
    WHERE t ~ 'Real Payer|NL91ABNA0417164300|090933755493|operation'"
}
SRC_CUSTOMERS="$(q smoke_src "SELECT count(*) FROM crm.customers")"

echo "== clone (the source API keeps running and stays connected) =="
"$ENVCTL" clone smoke_src smoke_clone --kind test --worker
URL="$(grep '^url=' "$ENVCTL_DIR/registry/smoke_clone.env" | cut -d= -f2-)"
DOC="$(curl -fsS "$URL/api/v1/meta/environment")"
[[ "$(jq -r .kind <<<"$DOC")" == test ]] && pass "meta/environment kind is test" || fail "kind: $DOC"
[[ "$(jq -r .name <<<"$DOC")" == smoke_clone ]] && pass "meta/environment name is the clone" || fail "name: $DOC"
[[ "$(jq -r .db_name <<<"$DOC")" == smoke_clone ]] && pass "clone runs on its own database" || fail "db: $DOC"

check "clone copies filesystem payload" cmp "$ENVCTL_DIR/envs/smoke_src/files/00/01/01234567-89ab-7000-8000-000000000001" "$ENVCTL_DIR/envs/smoke_clone/files/00/01/01234567-89ab-7000-8000-000000000001"
mv "$ENVCTL_DIR/envs/smoke_src/files" "$WORK/saved-files"
check "missing source payload directory rejects clone" bash -c "! '$ENVCTL' clone smoke_src smoke_missing --no-start"
check "failed payload clone removes database" test "$(q postgres "SELECT count(*) FROM pg_database WHERE datname = 'smoke_missing'")" = 0
check "failed payload clone is not registered" test ! -e "$ENVCTL_DIR/registry/smoke_missing.env"
mv "$WORK/saved-files" "$ENVCTL_DIR/envs/smoke_src/files"

echo "== credentials scrubbed =="
[[ "$(q smoke_clone "SELECT count(*) FROM portal.login_links")" == 0 ]] && pass "portal login links removed" || fail "login links"
[[ "$(q smoke_clone "SELECT count(*) FROM core.users WHERE oidc_subject IS NOT NULL")" == 0 ]] && pass "oidc subjects cleared" || fail "oidc"
[[ "$(q smoke_clone "SELECT count(*) FROM core.mail_outbox WHERE delivery = 'queued'")" == 0 ]] && pass "queued system mail cancelled" || fail "outbox"
[[ "$(q smoke_clone "SELECT count(*) FROM core.mail_outbox WHERE body LIKE '%SECRETTOKEN123%'")" == 0 ]] && pass "login tokens redacted in sent mail bodies" || fail "token in mail body"
[[ "$(q smoke_src "SELECT count(*) FROM core.mail_outbox WHERE body LIKE '%SECRETTOKEN123%'")" == 1 ]] && pass "source mail untouched" || fail "source mail changed"
[[ "$(q smoke_src "SELECT count(*) FROM portal.login_links")" == 1 ]] && pass "source keeps its data" || fail "source login links changed"
[[ "$(q smoke_clone "SELECT count(*) FROM crm.customers WHERE email = 'real.person@customer.com'")" == 1 ]] && pass "customer data copied (no anonymize)" || fail "customer copy"

echo "== outbound disabled =="
API_LOG="$ENVCTL_DIR/envs/smoke_clone/api.log"
WORKER_LOG="$ENVCTL_DIR/envs/smoke_clone/worker.log"
# Wait (bounded) for the worker's start-up lines; report when it exits before they appear.
WORKER_PID="$(grep '^worker_pid=' "$ENVCTL_DIR/registry/smoke_clone.env" | cut -d= -f2-)"
for _ in $(seq 1 60); do
  grep -q "worker started" "$WORKER_LOG" 2>/dev/null && break
  if ! kill -0 "$WORKER_PID" 2>/dev/null; then fail "worker exited before it started"; tail -n 10 "$WORKER_LOG" >&2 || true; break; fi
  sleep 1
done
check "API log shows the outbound safety banner" grep -q "OUTBOUND SAFETY" "$API_LOG"
check "worker log shows the outbound safety banner" grep -q "OUTBOUND SAFETY" "$WORKER_LOG"
check "worker never saw the shell's IMAP_HOST" grep -q "IMAP_HOST not set" "$WORKER_LOG"
check "worker did not poll IMAP" bash -c "! grep -qi 'IMAP poll failed' '$WORKER_LOG'"
check "worker writes mail to files" grep -q "MAIL_TRANSPORT=files" "$WORKER_LOG"
check "worker inherited no IMAP_* or SMTP_* variable" bash -c "! tr '\\0' '\\n' </proc/$WORKER_PID/environ | grep -q '^IMAP_\\|^SMTP_'"

echo "== isolation =="
q smoke_clone "INSERT INTO crm.customers (id, code, name) VALUES (gen_random_uuid(), 'ONLYCLONE', 'Only in clone')"
[[ "$(q smoke_src "SELECT count(*) FROM crm.customers WHERE code = 'ONLYCLONE'")" == 0 ]] && pass "write in the clone is absent from the source" || fail "leak into source"
[[ "$(q smoke_src "SELECT count(*) FROM crm.customers")" == "$SRC_CUSTOMERS" ]] && pass "source row count unchanged" || fail "source changed"

echo "== safety refusals =="
check "refuses an existing target" bash -c "! '$ENVCTL' clone smoke_src smoke_clone --no-start"
check "refuses to clone without a usable migration binary" bash -c "! ENVCTL_API_BIN=/nonexistent '$ENVCTL' clone smoke_src smoke_nobin --no-start"
[[ "$(q postgres "SELECT count(*) FROM pg_database WHERE datname = 'smoke_nobin'")" == 0 ]] && pass "failed clone left no database" || fail "database left behind"
printf '#!/bin/sh\nexit 1\n' >"$WORK/failbin" && chmod +x "$WORK/failbin"
check "a clone whose migration step fails is refused" bash -c "! ENVCTL_API_BIN='$WORK/failbin' '$ENVCTL' clone smoke_src smoke_nobin --no-start"
[[ "$(q postgres "SELECT count(*) FROM pg_database WHERE datname = 'smoke_nobin'")" == 0 ]] && pass "failed migration removed the restored target" || fail "restored target left behind"
# A program that is newer than these scripts: its tables may hold data the anonymizer does not know.
printf '#!/bin/sh\npsql -X -q -v ON_ERROR_STOP=1 -d smoke_nobin -c "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) VALUES (99990101000001, '"'newer'"', true, '"''"', 0)"\n' >"$WORK/newbin"
chmod +x "$WORK/newbin"
NEWER="$(ENVCTL_API_BIN="$WORK/newbin" "$ENVCTL" clone smoke_src smoke_nobin --anonymize --no-start 2>&1 || true)"
[[ "$NEWER" == *"99990101000001 is not in this checkout"* ]] && pass "an anonymized clone of a newer schema is refused" || fail "newer schema: $NEWER"
[[ "$(q postgres "SELECT count(*) FROM pg_database WHERE datname = 'smoke_nobin'")" == 0 ]] && pass "refused anonymized clone left no database" || fail "unscrubbed database left behind"
check "refuses an unsafe name" bash -c "! '$ENVCTL' clone smoke_src 'x; drop database postgres' --no-start"
check "refuses cloning onto the source" bash -c "! '$ENVCTL' clone smoke_src smoke_src --no-start"
check "refuses a password in --database-url" bash -c "! '$ENVCTL' --database-url postgresql://u:pw@127.0.0.1/x list"
check "refuses kind live" bash -c "! '$ENVCTL' create-empty smoke_live --kind live --no-start"
"$ENVCTL" register smoke_livereg --database smoke_src --kind live >/dev/null
check "refuses to drop a live-registered environment" bash -c "! '$ENVCTL' drop smoke_livereg --yes"
check "refuses to drop a database that is also registered as live" bash -c "! '$ENVCTL' drop smoke_src --yes"
rm -f "$ENVCTL_DIR/registry/smoke_livereg.env"
check "refuses to drop without confirmation" bash -c "! '$ENVCTL' drop smoke_clone </dev/null"

# Mail-only payloads must disappear; a surviving core.files reference must remain.
for suffix in 2 3; do
  mkdir -p "$ENVCTL_DIR/envs/smoke_src/files/00/0$suffix"
  printf 'private mail' >"$ENVCTL_DIR/envs/smoke_src/files/00/0$suffix/01234567-89ab-7000-8000-00000000000$suffix"
done
q smoke_src "INSERT INTO core.mail_outbox (id, company_id, to_address, subject, body, delivery,
  attachment_name, attachment_type, attachment_storage_key)
  SELECT gen_random_uuid(), id, 'private@example.test', 'private', 'body', 'sent',
    'mail.pdf', 'application/pdf', '01234567-89ab-7000-8000-000000000002' FROM core.companies LIMIT 1"
# An orphan models a removed raw-message reference as well as stale .tmp data.
echo "== anonymize =="
"$ENVCTL" clone smoke_src smoke_anon --kind tutorial --anonymize --no-start
check "anonymized clone retains surviving payload" cmp "$ENVCTL_DIR/envs/smoke_src/files/00/01/01234567-89ab-7000-8000-000000000001" "$ENVCTL_DIR/envs/smoke_anon/files/00/01/01234567-89ab-7000-8000-000000000001"
check "anonymized clone excludes removed mail payload" test ! -e "$ENVCTL_DIR/envs/smoke_anon/files/00/02/01234567-89ab-7000-8000-000000000002"
check "anonymized clone excludes unreferenced payload" test ! -e "$ENVCTL_DIR/envs/smoke_anon/files/00/03/01234567-89ab-7000-8000-000000000003"
[[ "$(q smoke_anon "SELECT count(*) FROM crm.customers WHERE email LIKE '%@customer.com'")" == 0 ]] && pass "customer e-mail anonymized" || fail "anon customers"
[[ "$(q smoke_anon "SELECT count(*) FROM crm.contact_emails WHERE email NOT LIKE '%@example.test'")" == 0 ]] && pass "contact e-mail anonymized" || fail "anon contacts"
[[ "$(q smoke_anon "SELECT count(*) FROM crm.contact_phones WHERE normalized = '32475112233' OR number NOT LIKE '+32 470 %' OR normalized <> regexp_replace(number, '[^0-9]', '', 'g')")" == 0 ]] && pass "contact phones anonymized" || fail "anon phones"
[[ "$(q smoke_anon "SELECT count(*) FROM core.users WHERE email = 'admin@example.com'")" == 1 ]] && pass "admin user kept for sign-in" || fail "admin kept"
[[ "$(q smoke_src "SELECT count(*) FROM crm.customers WHERE email = 'real.person@customer.com'")" == 1 ]] && pass "source not anonymized" || fail "source anon"
[[ "$(bank_text smoke_src)" == 6 ]] && pass "source bank statement untouched" || fail "source bank statement"
[[ "$(bank_text smoke_anon)" == 0 ]] && pass "payers removed from bank statements, their entries and the ledger exports" || fail "anon bank statement"
[[ "$(q smoke_anon "SELECT count(*) FROM finance.bank_statement_lines l JOIN accounting.journal_lines g ON g.id = l.ledger_line_id
  WHERE l.amount = 5 AND g.debit = 5 AND l.details->0->>'amount' = '5'")" == 1 ]] && pass "bank amounts and links kept" || fail "anon bank amounts"
check "posted entries of the clone are immutable again" bash -c "! psql -X -q -v ON_ERROR_STOP=1 -d smoke_anon -c \"UPDATE accounting.journal_lines SET label = 'x'\""

echo "== server identity =="
cp "$ENVCTL_DIR/registry/smoke_anon.env" "$WORK/anon.env.bak"
sed -i 's/^server=.*/server=other-host:1/' "$ENVCTL_DIR/registry/smoke_anon.env"
check "refuses to drop an environment registered for another server" bash -c "! '$ENVCTL' drop smoke_anon --yes"
check "refuses to clone an environment registered for another server" bash -c "! '$ENVCTL' clone smoke_anon smoke_xserver --no-start"
cp "$WORK/anon.env.bak" "$ENVCTL_DIR/registry/smoke_anon.env"

echo "== versions, status, drop =="
"$ENVCTL" versions
"$ENVCTL" list
"$ENVCTL" drop smoke_clone --yes
"$ENVCTL" drop smoke_anon --yes
"$ENVCTL" drop smoke_src --yes
[[ "$(q postgres "SELECT count(*) FROM pg_database WHERE datname LIKE 'smoke\_%'")" == 0 ]] && pass "databases dropped" || fail "databases remain"
check "clone instance stopped" bash -c "! curl -fsS -m 2 '$URL/api/v1/meta/environment'"

if ((FAILS > 0)); then echo "$FAILS check(s) failed" >&2; exit 1; fi
echo "envctl smoke test passed"
