#!/usr/bin/env bash
# advance.sh NAME: after a good take of part NAME (letters, digits, _), make its end (the next chapter just started) the starting point for record.sh.
set -euo pipefail
[[ "${1:-}" =~ ^[a-z0-9_]+$ ]] || { echo "usage: advance.sh NAME" >&2; exit 2; }
. "$(dirname "$0")/env.sh"
[ -f "$VIDEO_WORK/state-next.json" ] || { echo "no finished take to continue from" >&2; exit 1; }
# Keep the old starting point, in case the part that was just filmed needs another take (restore.sh).
OLD="${E2E_DB_NAME}_keep_$1"
db "drop database if exists $OLD with (force)"
db "alter database ${E2E_DB_NAME}_start rename to $OLD"
cp "$VIDEO_WORK/state.json" "$VIDEO_WORK/state-keep-$1.json"
db "drop database if exists ${E2E_DB_NAME}_start with (force)"
db "create database ${E2E_DB_NAME}_start template ${E2E_DB_NAME}"
mv "$VIDEO_WORK/state-next.json" "$VIDEO_WORK/state.json"
echo "ready to record the next part"
