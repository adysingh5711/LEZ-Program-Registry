#!/usr/bin/env bash
# Deploy artifacts/registry.bin through the LEZ program loader (wallet, never spel deploy: ADR-01).
# Usage: deploy.sh local   (testnet comes with P6-02)
# Needs a running local sequencer (scripts/lez-local.sh start). Uses only the wallet in .lez/local.
# Prints the program account ID and saves it to .lez/local/registry_id. Reruns reuse the saved ID
# while the chain still holds a header with the committed image id; after a reset they redeploy.
# SPEL upgrade (ADR-01), after SPEL pins LEZ rc3 or later and scripts/e2e-spel-send.sh prints PASS:
#   1. bump SPEL_REV in pins.env to that commit (scripts/spel.sh rebuilds the tool).
#   2. switch the deploy line below to `scripts/spel.sh deploy` (spel.toml names the IDL and binary).
#   3. regenerate the IDL: scripts/check-idl.sh --write, then commit it.
#   4. update the ADR-01 recheck in docs/decisions.md. Today the deploy behaviour is unchanged.
set -euo pipefail
[ "${1:-}" = local ] || { echo "usage: $0 local" >&2; exit 2; }
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
. "$REPO/pins.env"
LEZ=${LEZ:-/Users/aditya/Dev/Hackathons/logos-works/logos-execution-zone-v0.4}
export LEE_WALLET_HOME_DIR=$REPO/.lez/local/wallet LEE_WALLET_PASSWORD=
W=$LEZ/target/release/wallet
wallet() { "$W" "$@" </dev/null; }
BIN=$REPO/artifacts/registry.bin
IDF=$REPO/.lez/local/registry_id
WANT=$(cat "$REPO/artifacts/image_id.txt")
# Loader actor and public dev funder key: both public constants of LEZ v0.4.0-rc3 (see deploy-fixture.sh).
LOADER=JAQ5MVHbCkSYRzXunsrNuM2m1LS859PGveHfoYPAmcvZ
FUNDER_KEY=7f273098f25b71e6c005a9519f2678da8d1c7f01f6a27778e2d9948abdf901fb

wallet check-health >/dev/null || { echo "sequencer not up: scripts/lez-local.sh start" >&2; exit 1; }
[ -f "$BIN" ] || { echo "missing $BIN: scripts/build-guest.sh" >&2; exit 1; }

# Image id the chain holds for header account $1 (empty when none): loader state = tag(1) image_id(32) ...
chain_image_id() {
  local raw hex
  raw=$(wallet account get --raw --scope "$LOADER" --account-id "Public/$1" 2>&1) || return 0
  hex=$(echo "$raw" | grep -o '"'"$LOADER"'": *"[0-9a-f]*"' | grep -o '[0-9a-f]\{40,\}') || return 0
  echo "${hex:2:64}"
}

if [ -f "$IDF" ] && [ "$(chain_image_id "$(cat "$IDF")")" = "$WANT" ]; then
  echo "already deployed"; echo "PROGRAM_ID=$(cat "$IDF")"; exit 0
fi

wallet account import public --private-key "$FUNDER_KEY" >/dev/null 2>&1 || true
FUNDER=$(wallet account list 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | while read -r a; do
  wallet account get --account-id "$a" 2>&1 | grep -q 'Balance [1-9]' && { echo "$a"; break; }; done)
[ -n "$FUNDER" ] || { echo "no funded account in wallet" >&2; exit 1; }
TAG=$(date +%s)
new() { wallet account new public --label "$1-$TAG" 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | head -1; }
HEADER=$(new registry-header); SEGS=$(new registry-seg0)

# The wallet refuses a wrong segment count before uploading ("splits into N segment(s)"): probe with one, top up to N.
deploy() { wallet program-loader deploy --elf "$BIN" --header "$HEADER" --payer "$FUNDER" --segments $SEGS 2>&1; }
OUT=$(deploy || true)
N=$(echo "$OUT" | sed -n 's/.*splits into \([0-9]*\) segment.*/\1/p')
if [ -n "$N" ]; then
  for i in $(seq 1 $((N - 1))); do SEGS="$SEGS $(new registry-seg$i)"; done
  OUT=$(deploy)
fi
echo "$OUT"
echo "$OUT" | grep -q 'Program deployed' || { echo "deploy failed" >&2; exit 1; }

ID=${HEADER#Public/}
GOT=$(chain_image_id "$ID")
[ "$GOT" = "$WANT" ] || { echo "image id on chain ($GOT) differs from artifacts/image_id.txt ($WANT)" >&2; exit 1; }
echo "$ID" > "$IDF"
echo "PROGRAM_ID=$ID"
echo "IMAGE_ID=$GOT"
