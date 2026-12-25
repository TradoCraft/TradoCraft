#!/usr/bin/env bash
# restore.sh NAME: go back to the starting point of part NAME that advance.sh kept.
set -euo pipefail
[[ "${1:-}" =~ ^[a-z0-9_]+$ ]] || { echo "usage: restore.sh NAME" >&2; exit 2; }
. "$(dirname "$0")/env.sh"
[ -f "$VIDEO_WORK/state-keep-$1.json" ] || { echo "nothing kept for $1" >&2; exit 1; }
# From here on an earlier take no longer matches the database.
rm -f "$VIDEO_WORK/state-next.json"
db "drop database if exists ${E2E_DB_NAME}_start with (force)"
db "create database ${E2E_DB_NAME}_start template ${E2E_DB_NAME}_keep_$1"
cp "$VIDEO_WORK/state-keep-$1.json" "$VIDEO_WORK/state.json"
echo "back at the start of $1"
