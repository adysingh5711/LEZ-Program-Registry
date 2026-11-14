#!/usr/bin/env bash
# Regenerate idl/registry.json with stock SPEL and fail if it differs from the committed file.
# Pass --write to refresh the committed file instead.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
gen() { "$REPO/scripts/spel.sh" generate-idl "$REPO/program/registry_core" --message Msg --state State --events events --namespace lez_registry; }
if [ "${1:-}" = "--write" ]; then gen > "$REPO/idl/registry.json"; echo "wrote idl/registry.json"; exit 0; fi
TMP=$(mktemp); trap 'rm -f "$TMP"' EXIT
gen > "$TMP"
diff -u "$REPO/idl/registry.json" "$TMP" || { echo "idl/registry.json is stale: run scripts/check-idl.sh --write" >&2; exit 1; }
echo "idl/registry.json is up to date"
