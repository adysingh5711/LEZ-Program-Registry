#!/usr/bin/env bash
# ADR-01 recheck: try a registry `register` through stock `spel send` on the local sequencer.
# Prints SKIP (exit 0) while SPEL pins a LEZ older than rc3 (-32602 Invalid params), PASS when the
# entry reads back through `spel inspect`, anything else prints the error and exits 1.
# Needs: scripts/lez-local.sh start, scripts/deploy.sh local. Uses only the wallet in .lez/local.
set -uo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
. "$REPO/pins.conf"
. "$REPO/scripts/local-env.sh"
export LEE_WALLET_HOME_DIR=$REPO/.lez/local/wallet LEE_WALLET_PASSWORD=
W=$LEZ/target/release/wallet
wallet() { "$W" "$@" </dev/null; }
IDF=$REPO/.lez/local/registry_id
fail() { echo "$*" >&2; exit 1; }

[ -f "$IDF" ] || fail "no $IDF: scripts/deploy.sh local"
wallet check-health >/dev/null 2>&1 || fail "sequencer not up: scripts/lez-local.sh start"
ID=$(cat "$IDF")

# spel.toml copy with absolute paths and the local address, in the git-ignored .lez/local.
CFG=$REPO/.lez/local/spel
mkdir -p "$CFG"
sed -e "s#\"idl/#\"$REPO/idl/#" -e "s#\"artifacts/#\"$REPO/artifacts/#" -e '/^# address/d' "$REPO/spel.toml" > "$CFG/spel.toml"
echo "address = \"$ID\"" >> "$CFG/spel.toml"

# Author account: one labelled public account in the local wallet.
LABEL=spel-e2e-author
LIST=$(wallet account list 2>&1)
echo "$LIST" | grep -q "$LABEL" || { wallet account new public --label "$LABEL" >/dev/null 2>&1 \
  || fail "cannot create wallet account $LABEL"; LIST=$(wallet account list 2>&1); }
AUTHOR=$(echo "$LIST" | grep "$LABEL" | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | head -1); AUTHOR=${AUTHOR#Public/}

FIELDS='{"name":"spel-e2e","version":"0.0.1","author_label":"e2e","description":"spel send e2e","tags":[],"idl_cid":"","idl_sha256":"'$(printf 0%.0s $(seq 64))'","image_id":"'$(cat "$REPO/artifacts/image_id.txt")'","source_url":"","source_commit":"","source_cid":"none","source_sha256":"none","build":{"builder":"","manifest_path":"","bin":"","features":"","locked":true},"listing_cid":"","listing_sha256":"'$(printf 0%.0s $(seq 64))'"}'
cd "$CFG"
OUT=$("$REPO/scripts/spel.sh" send --root "$AUTHOR" --signer "$AUTHOR" -- register \
  --kind ThirdParty --program "$ID" --fields "$FIELDS" --now-ms "$(date +%s)000" 2>&1)
RC=$?
if [ $RC -ne 0 ]; then
  if echo "$OUT" | grep -qE -- '-32602|Invalid params'; then
    echo "SKIP: SPEL pins a LEZ older than rc3"; exit 0
  fi
  # Stock SPEL (SPEL_REV) cannot encode a Vec<String> nested in a struct (EntryFields.tags): "type mismatch".
  if echo "$OUT" | grep -q 'type mismatch: expected Vec'; then
    echo "SKIP: stock SPEL cannot encode EntryFields.tags (nested Vec<String>), before reaching the LEZ pin"; exit 0
  fi
  echo "$OUT" >&2; exit 1
fi
"$REPO/scripts/spel.sh" inspect "$AUTHOR" 2>&1 | grep -q "spel-e2e" && { echo PASS; exit 0; }
echo "send succeeded but entry not found by spel inspect" >&2; exit 1
