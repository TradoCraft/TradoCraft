#!/usr/bin/env bash
# prepare.sh PART_DIR: play every chapter before this part's on a fresh database (headless), then keep the
# database (as a template) and the browser state, so that each take starts from exactly the same point.
# PART_DIR/before holds the name of the test.step in e2e/tests/tutorial.spec.ts at which to stop.
set -euo pipefail
. "$(dirname "$0")/env.sh"
PART="$(cd "$1" && pwd)"; SPEC="$VIDEO_WORK/prep/zz-video-prep.spec.ts"
trap stop_servers EXIT
# From here on an earlier take no longer matches the database.
rm -f "$VIDEO_WORK/state-next.json"
db "drop database if exists ${E2E_DB_NAME} with (force)"; db "drop database if exists ${E2E_DB_NAME}_start with (force)"
db "create database ${E2E_DB_NAME}"
start_servers
# The chapters live in one long test: take it up to the stopping step and save the browser state there.
mkdir -p "$VIDEO_WORK/prep"
node - "$ROOT/e2e" "$(cat "$PART/before")" "$SPEC" "$VIDEO_WORK/state.json" <<'JS'
const fs = require('fs'); const [e2e, stop, out, state] = process.argv.slice(2);
const s = fs.readFileSync(`${e2e}/tests/tutorial.spec.ts`, 'utf8'); const i = s.indexOf(`  await test.step('${stop}`);
if (i < 0) throw new Error(`no step "${stop}" in the tutorial test`);
const body = s.slice(0, i).replaceAll("'../playwright.config'", `'${e2e}/playwright.config'`).replaceAll("'./flutter'", `'${e2e}/tests/flutter'`);
fs.writeFileSync(out, `${body}  await page.waitForTimeout(2000);\n  await page.context().storageState({ path: ${JSON.stringify(state)}, indexedDB: true });\n});\n`);
JS
export NODE_PATH="$ROOT/e2e/node_modules"
cd "$ROOT/e2e"
npx playwright test -c "$HERE/playwright.prep.config.ts" --trace off
stop_servers
db "create database ${E2E_DB_NAME}_start template ${E2E_DB_NAME}"
echo "prepared: database ${E2E_DB_NAME}_start, $VIDEO_WORK/state.json"
