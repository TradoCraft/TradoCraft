# Sourced by the other scripts. Everything can be overridden from the environment.
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="$(cd "$HERE/../.." && pwd)"
VIDEO_WORK="${VIDEO_WORK:-$ROOT/target/tutorial-video}"; mkdir -p "$VIDEO_WORK"
VIDEO_WORK="$(cd "$VIDEO_WORK" && pwd)"; export VIDEO_WORK
export VIDEO_PY="${VIDEO_PY:-python3}"
export PIPER_MODEL="${PIPER_MODEL:-$HOME/.local/share/piper/en_US-ryan-high.onnx}"
export E2E_API_BIN="${E2E_API_BIN:-$ROOT/target/release/tradocraft-api}"
export E2E_API_PORT="${E2E_API_PORT:-18080}" E2E_WEB_PORT="${E2E_WEB_PORT:-18088}"
export E2E_DB_NAME="${E2E_DB_NAME:-tradocraft_video}"
export VIDEO_PG="${E2E_PG_URL:-postgresql://tradocraft:tradocraft@localhost}"
# VIDEO_CHROMIUM: a Chromium to use instead of the one Playwright installs.
export VIDEO_CHROMIUM="${VIDEO_CHROMIUM:-}"
# These scripts drop and recreate databases: never the one the repository's .env names.
(cd "$ROOT/e2e" && node -e "for (const n of process.argv.slice(1)) require('./lib.cjs').guardDbName(n)" "$E2E_DB_NAME" "${E2E_DB_NAME}_start" "${E2E_DB_NAME}_next") || exit 1
API_PID=""; WEB_PID=""; WORKER_PID=""

stop_servers() {
  if [ -n "$WORKER_PID" ]; then kill "$WORKER_PID" 2>/dev/null || true; wait "$WORKER_PID" 2>/dev/null || true; fi
  if [ -n "$API_PID" ]; then kill "$API_PID" 2>/dev/null || true; wait "$API_PID" 2>/dev/null || true; fi
  if [ -n "$WEB_PID" ]; then kill "$WEB_PID" 2>/dev/null || true; wait "$WEB_PID" 2>/dev/null || true; fi
  API_PID=""; WEB_PID=""; WORKER_PID=""
}
# wait_url URL PID: until the server PID answers there.
wait_url() { for _ in $(seq 120); do kill -0 "$2" 2>/dev/null || break; curl -fs -o /dev/null --noproxy '*' "$1" && return 0; sleep 0.5; done; echo "no answer from $1" >&2; return 1; }
# start_servers: the API on the existing database $E2E_DB_NAME (tutorial environment), and the web build.
start_servers() {
  # An old server on these ports would answer instead, with another database behind it.
  local port
  for port in "$E2E_API_PORT" "$E2E_WEB_PORT"; do
    if (exec 3<> "/dev/tcp/127.0.0.1/$port") 2>/dev/null; then echo "port $port is already in use" >&2; return 1; fi
  done
  ( cd "$ROOT/e2e" && export DATABASE_URL="$VIDEO_PG/$E2E_DB_NAME" AUTH_MODE=dev SEED_DEV_DATA=true APP_ENV_KIND=tutorial \
      APP_ENV_NAME=tutorial BIND_ADDR="127.0.0.1:$E2E_API_PORT" TEMPLATE_DIR="$ROOT/templates" RUST_LOG=warn MAIL_TRANSPORT=files \
      && exec "$E2E_API_BIN" ) > "$VIDEO_WORK/api.log" 2>&1 & API_PID=$!
  node "$ROOT/e2e/static-server.mjs" "$ROOT/app/build/web" "$E2E_WEB_PORT" > "$VIDEO_WORK/web.log" 2>&1 & WEB_PID=$!
  wait_url "http://127.0.0.1:$E2E_API_PORT/api/v1/meta/environment" "$API_PID" && wait_url "http://127.0.0.1:$E2E_WEB_PORT/" "$WEB_PID"
}
# start_worker: the background worker on the same database. Its mail goes to files in the work folder.
start_worker() {
  local bin="${E2E_WORKER_BIN:-$ROOT/target/release/tradocraft-worker}"
  # From the folder it will be started in: the path may be relative.
  if ! (cd "$VIDEO_WORK" && [ -x "$bin" ]); then echo "no worker at $bin: cargo build --release -p tradocraft-worker" >&2; return 1; fi
  mkdir -p "$VIDEO_WORK/outbox"
  ( cd "$VIDEO_WORK" && export DATABASE_URL="$VIDEO_PG/$E2E_DB_NAME" APP_ENV_KIND=tutorial APP_ENV_NAME=tutorial \
      TEMPLATE_DIR="$ROOT/templates" MAIL_TRANSPORT=files MAIL_FILES_DIR="$VIDEO_WORK/outbox" POLL_SECONDS=3 RUST_LOG=warn \
      && exec "$bin" ) > "$VIDEO_WORK/worker.log" 2>&1 & WORKER_PID=$!
  # A worker that cannot start (a wrong setting, no database) stops at once.
  sleep 2
  kill -0 "$WORKER_PID" 2>/dev/null || { echo "the worker stopped:" >&2; tail -5 "$VIDEO_WORK/worker.log" >&2; return 1; }
}
db() { psql "$VIDEO_PG/postgres" -v ON_ERROR_STOP=1 -q -c "$1"; }
