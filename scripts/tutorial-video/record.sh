#!/usr/bin/env bash
# record.sh PART_DIR: film one take, starting from what prepare.sh saved. Writes take.mkv and marks.json.
set -euo pipefail
. "$(dirname "$0")/env.sh"
VIDEO_PART="$(cd "$1" && pwd)"; export VIDEO_PART
export NODE_PATH="$ROOT/e2e/node_modules" DISPLAY="${VIDEO_DISPLAY:-:97}"
Xvfb "$DISPLAY" -screen 0 1920x1080x24 -nolisten tcp > "$VIDEO_WORK/xvfb.log" 2>&1 & XVFB_PID=$!
trap 'stop_servers; kill $XVFB_PID' EXIT
# From here on an earlier take no longer matches the database.
rm -f "$VIDEO_WORK/state-next.json" "$VIDEO_WORK/marks.json"
db "drop database if exists ${E2E_DB_NAME} with (force)"; db "create database ${E2E_DB_NAME} template ${E2E_DB_NAME}_start"
start_servers
# A part with a file named "worker" is filmed with the background worker, which sends the mail (to files).
if [ -e "$VIDEO_PART/worker" ]; then start_worker; fi
cd "$ROOT/e2e" && npx playwright test -c "$HERE/playwright.record.config.ts" --trace off
