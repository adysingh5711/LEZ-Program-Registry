#!/usr/bin/env bash
# Load test for the lez_registry core module in a real `logoscore` daemon.
# Usage: tests/load.sh path/to/lez_registry.lgx
# Needs `logoscore` and `lgpm`: set LOGOSCORE and LGPM, or leave them unset to build both at the
# revisions of the builder doctest (cross-language-composition-reverse) with nix.
# The module depends on storage_module (metadata.json): set STORAGE_LGX to its .lgx, or leave it unset
# to build the one at STORAGE_MODULE_TAG (pins.conf) with nix.
# Everything runs under a scratch HOME and modules folder. The daemon always stops on exit.
set -euo pipefail
lgx=$(cd "$(dirname "${1:?usage: load.sh <lez_registry.lgx>}")" && pwd)/$(basename "$1")
tmp=$(mktemp -d)
export HOME=$tmp/home XDG_CONFIG_HOME=$tmp/home/cfg XDG_CACHE_HOME=$tmp/home/cache
mkdir -p "$HOME"

if [ -z "${LOGOSCORE:-}" ]; then
  nix build 'github:logos-co/logos-logoscore-cli/616cb079a5828caecfafd6d4e432519c864e3fb1' --out-link "$tmp/logos"
  LOGOSCORE=$tmp/logos/bin/logoscore
  MODULES_SRC=$tmp/logos/modules
fi
if [ -z "${LGPM:-}" ]; then
  nix build 'github:logos-co/logos-package-manager#cli' --out-link "$tmp/lgpm"
  LGPM=$tmp/lgpm/bin/lgpm
fi

stop() {
  "$LOGOSCORE" stop >/dev/null 2>&1 || true
  sleep 1
  [ -z "${PID:-}" ] || kill "$PID" 2>/dev/null || true
  [ ! -s "${tmp:-}/daemon.log" ] || [ -z "${SHOW_LOG:-}" ] || cat "$tmp/daemon.log"
  chmod -R u+w "$tmp" 2>/dev/null || true
  rm -rf "$tmp"
}
trap stop EXIT

mkdir -p "$tmp/modules"
# The daemon needs its bundled helper modules next to ours (capability_module).
[ -z "${MODULES_SRC:-}" ] || cp -RL "$MODULES_SRC"/. "$tmp/modules"/
if [ -z "${STORAGE_LGX:-}" ]; then
  . "$(dirname "$0")/../../../pins.conf"
  nix build "github:logos-co/logos-storage-module/$STORAGE_MODULE_TAG#lgx" --out-link "$tmp/storage"
  STORAGE_LGX=$(ls "$tmp"/storage/*.lgx)
fi
for f in "$STORAGE_LGX" "$lgx"; do
  "$LGPM" --modules-dir "$tmp/modules" --allow-unsigned install --file "$f" | grep -q "Installed to:"
done

"$LOGOSCORE" -D -m "$tmp/modules" >"$tmp/daemon.log" 2>&1 &
PID=$!
for _ in $(seq 30); do "$LOGOSCORE" status 2>&1 | grep -q '"status":"running"' && break; sleep 1; done

# A reply is JSON or starts with "error: ". `logoscore call` wraps it as {"result": ...}.
check() { # name expected-substring cmd...
  local name=$1 want=$2; shift 2
  local out; out=$("$@" 2>&1) || { echo "FAIL $name: $out"; exit 1; }
  echo "$out" | grep -q "$want" || { echo "FAIL $name: wanted '$want' in: $out"; exit 1; }
  echo "ok   $name: $(echo "$out" | cut -c1-120)"
}

ID=11111111111111111111111111111111 # 32 zero bytes in base58
check load "lez_registry" "$LOGOSCORE" load-module lez_registry
check getConfig 'sequencer_url' "$LOGOSCORE" call lez_registry getConfig '{}'
# No config file yet (a fresh Basecamp install): the testnet profile has no URL, and the reply must say so.
check no-url 'no sequencer URL is set' "$LOGOSCORE" call lez_registry resolveProgram "{\"program\":\"$ID\"}"
# A dead sequencer URL: resolveProgram must answer with an error string, not hang or crash.
check setConfig 'http://127.0.0.1:1' "$LOGOSCORE" call lez_registry setConfig '{"sequencer_url":"http://127.0.0.1:1"}'
check resolveProgram 'error: ' "$LOGOSCORE" call lez_registry resolveProgram "{\"program\":\"$ID\"}"
check bad-arg 'missing `program`' "$LOGOSCORE" call lez_registry resolveProgram '{}'
# getListing needs no chain: an empty pointer is a status, a bad size or hash is an error string (no storage call).
check getListing-none 'status[^a-z]*:[^a-z]*none' "$LOGOSCORE" call lez_registry getListing '{"cid":""}'
check getListing-size 'error: `size` must be 32, 64 or 128' "$LOGOSCORE" call lez_registry getListing '{"cid":"","size":48}'
check getListing-sha 'error: `sha256` must be 64 hex' "$LOGOSCORE" call lez_registry getListing '{"cid":"x","sha256":"zz"}'
echo "PASS: lez_registry loads in logoscore and answers"
