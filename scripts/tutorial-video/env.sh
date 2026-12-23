# Sourced by the other scripts. Everything can be overridden from the environment.
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="$(cd "$HERE/../.." && pwd)"
export VIDEO_WORK="${VIDEO_WORK:-$ROOT/target/tutorial-video}"
export VIDEO_PY="${VIDEO_PY:-python3}"
export PIPER_MODEL="${PIPER_MODEL:-$HOME/.local/share/piper/en_US-ryan-high.onnx}"
export E2E_API_BIN="${E2E_API_BIN:-$ROOT/target/release/tradocraft-api}"
export E2E_API_PORT="${E2E_API_PORT:-18080}" E2E_WEB_PORT="${E2E_WEB_PORT:-18088}"
export E2E_DB_NAME="${E2E_DB_NAME:-tradocraft_video}"
export VIDEO_PG="${E2E_PG_URL:-postgresql://tradocraft:tradocraft@localhost}"
# VIDEO_CHROMIUM: a Chromium to use instead of the one Playwright installs.
export VIDEO_CHROMIUM="${VIDEO_CHROMIUM:-}"
mkdir -p "$VIDEO_WORK"
API_PID=""; WEB_PID=""

stop_servers() {
  if [ -n "$API_PID" ]; then kill "$API_PID" 2>/dev/null || true; wait "$API_PID" 2>/dev/null || true; fi
  if [ -n "$WEB_PID" ]; then kill "$WEB_PID" 2>/dev/null || true; wait "$WEB_PID" 2>/dev/null || true; fi
  API_PID=""; WEB_PID=""
}
wait_url() { for _ in $(seq 120); do curl -fs -o /dev/null --noproxy '*' "$1" && return 0; sleep 0.5; done; echo "no answer from $1" >&2; return 1; }
# start_servers: the API on the existing database $E2E_DB_NAME (tutorial environment), and the web build.
start_servers() {
  ( cd "$ROOT/e2e" && export DATABASE_URL="$VIDEO_PG/$E2E_DB_NAME" AUTH_MODE=dev SEED_DEV_DATA=true APP_ENV_KIND=tutorial \
      APP_ENV_NAME=tutorial BIND_ADDR="127.0.0.1:$E2E_API_PORT" TEMPLATE_DIR="$ROOT/templates" RUST_LOG=warn MAIL_TRANSPORT=files \
      && exec "$E2E_API_BIN" ) > "$VIDEO_WORK/api.log" 2>&1 & API_PID=$!
  node "$ROOT/e2e/static-server.mjs" "$ROOT/app/build/web" "$E2E_WEB_PORT" > "$VIDEO_WORK/web.log" 2>&1 & WEB_PID=$!
  wait_url "http://127.0.0.1:$E2E_API_PORT/api/v1/meta/environment" && wait_url "http://127.0.0.1:$E2E_WEB_PORT/"
}
db() { psql "$VIDEO_PG/postgres" -v ON_ERROR_STOP=1 -q -c "$1"; }
