#!/usr/bin/env bash
# advance.sh NAME: after a good take of part NAME (letters, digits, _), make its end (the next chapter just started) the starting point for record.sh.
set -euo pipefail
[[ "${1:-}" =~ ^[a-z0-9_]+$ ]] || { echo "usage: advance.sh NAME" >&2; exit 2; }
. "$(dirname "$0")/env.sh"
[ -f "$VIDEO_WORK/state-next.json" ] || { echo "no finished take to continue from" >&2; exit 1; }
# Keep the old starting point, in case the part that was just filmed needs another take (restore.sh).
OLD="${E2E_DB_NAME}_keep_$1" START="${E2E_DB_NAME}_start" NEXT="${E2E_DB_NAME}_next"
# The new start is made first; after a failure this can simply be run again.
db "drop database if exists $NEXT with (force)"
db "create database $NEXT template ${E2E_DB_NAME}"
cp "$VIDEO_WORK/state.json" "$VIDEO_WORK/state-keep-$1.json"
if [ "$(psql "$VIDEO_PG/postgres" -Atc "select 1 from pg_database where datname = '$START'")" = 1 ]; then
  db "drop database if exists $OLD with (force)"
  db "alter database $START rename to $OLD"
fi
db "alter database $NEXT rename to $START"
mv "$VIDEO_WORK/state-next.json" "$VIDEO_WORK/state.json"
echo "ready to record the next part"
