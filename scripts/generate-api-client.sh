#!/usr/bin/env bash
# Regenerates api/openapi.json from the Rust code and the Dart client from it.
set -euo pipefail
cd "$(dirname "$0")/.."
# Written next to the spec and moved into place only when the build and the export worked, so a
# failure leaves the checked-in spec as it was.
tmp="$(mktemp api/openapi.json.XXXXXX)"
trap 'rm -f "$tmp"' EXIT
cargo run -q -p tradocraft-api -- openapi >"$tmp"
[[ -s "$tmp" ]] || { echo "generate-api-client: the openapi export was empty" >&2; exit 1; }
chmod 644 "$tmp"
mv "$tmp" api/openapi.json
cd app
dart run swagger_parser
dart run build_runner build -d
