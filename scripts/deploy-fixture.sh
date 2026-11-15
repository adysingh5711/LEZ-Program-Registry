#!/usr/bin/env bash
# Build e2e/fixtures/hello (Docker, risc0 builder from pins.conf), deploy it through the program loader on the
# local sequencer, print the program (header) account ID and the image ID read back from the chain.
# Needs: scripts/lez-local.sh build && start, Docker running. Output last lines: PROGRAM_ID=... IMAGE_ID=...
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
. "$REPO/pins.conf"
. "$REPO/scripts/local-env.sh"
export LEE_WALLET_HOME_DIR=$REPO/.lez/local/wallet LEE_WALLET_PASSWORD=
W=$LEZ/target/release/wallet
wallet() { "$W" "$@" </dev/null; }
OUT=$REPO/.lez/build/hello-target
BIN=${HELLO_BIN:-$OUT/riscv32im-risc0-zkvm-elf/docker/hello.bin}  # HELLO_BIN: deploy this exact .bin (docs/verify.md)
# Public dev key from the LEZ Justfile (funded in the local genesis), used as fee payer.
FUNDER_KEY=7f273098f25b71e6c005a9519f2678da8d1c7f01f6a27778e2d9948abdf901fb

wallet check-health >/dev/null || { echo "sequencer not up: scripts/lez-local.sh start" >&2; exit 1; }

# 1. build the guest (skip when already built; FORCE=1 rebuilds)
if [ ! -f "$BIN" ] || [ -n "${FORCE:-}" ]; then
  CARGO_TARGET_DIR=$OUT RISC0_DOCKER_CONTAINER_TAG=$BUILDER_TAG \
    cargo risczero build --manifest-path "$REPO/e2e/fixtures/hello/Cargo.toml"
fi
ls -l "$BIN"

# 2. accounts: funder (idempotent import), one header, N segments (N is reported by the wallet, see step 3)
wallet account import public --private-key "$FUNDER_KEY" >/dev/null 2>&1 || true
FUNDER=$(wallet account list 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | while read -r a; do
  wallet account get --account-id "$a" 2>&1 | grep -q 'Balance [1-9]' && { echo "$a"; break; }; done)
[ -n "$FUNDER" ] || { echo "no funded account in wallet" >&2; exit 1; }
TAG=$(date +%s)
new() { wallet account new public --label "$1-$TAG" 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | head -1; }
HEADER=$(new hello-header); SEGS=$(new hello-seg0)

# 3. deploy (segments upload tail-to-head, then the header). The wallet refuses a wrong segment count before
#    uploading anything ("splits into N segment(s)"), so probe with one and top up to N.
deploy() { wallet program-loader deploy --elf "$BIN" --header "$HEADER" --payer "$FUNDER" --segments $SEGS 2>&1; }
OUTP=$(deploy || true)
N=$(echo "$OUTP" | sed -n 's/.*splits into \([0-9]*\) segment.*/\1/p')
if [ -n "$N" ]; then
  for i in $(seq 1 $((N - 1))); do SEGS="$SEGS $(new hello-seg$i)"; done
  OUTP=$(deploy)
fi
echo "$OUTP"
echo "$OUTP" | grep -q 'Program deployed' || { echo "deploy failed" >&2; exit 1; }

# 4. read the header back: loader actor state at (header, 0xFE..FE), borsh LoaderEntry::Header
LOADER=JAQ5MVHbCkSYRzXunsrNuM2m1LS859PGveHfoYPAmcvZ
RAW=$(wallet account get --raw --scope "$LOADER" --account-id "$HEADER" 2>&1)
echo "$RAW"
HEX=$(echo "$RAW" | grep -o '"'"$LOADER"'": *"[0-9a-f]*"' | grep -o '[0-9a-f]\{40,\}')
echo "PROGRAM_ID=${HEADER#Public/}"
# layout: 1 tag byte (00 = Header), image_id (32 bytes), first segment (32 bytes), immutable (1 byte)
echo "IMAGE_ID=${HEX:2:64}"
