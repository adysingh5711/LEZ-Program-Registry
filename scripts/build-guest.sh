#!/usr/bin/env bash
# Reproducible build of the registry guest in the pinned risc0 builder container (BUILDER_TAG in pins.conf).
# Writes artifacts/registry.bin and artifacts/image_id.txt (hex, as the program loader computes it).
# One build path only: `lez-registry build` (sdk/src/verify/rebuild.rs). A host build or embed_methods()
# gives another image id. Needs Docker running, cargo-risczero (RISC0_VERSION) and r0vm.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"
. "$REPO/pins.conf"
# The guest has its own lockfile (ADR-25). Its zkVM crate must stay at the pinned version.
grep -A1 '^name = "risc0-zkvm"$' program/methods/guest/Cargo.lock | grep -qx "version = \"$RISC0_VERSION\"" \
  || { echo "program/methods/guest/Cargo.lock: risc0-zkvm is not $RISC0_VERSION (pins.conf)" >&2; exit 1; }
OUT=$REPO/.lez/build/registry
rm -rf "$OUT"   # clean build every time: stale binaries give stale image ids
cargo run -q -p lez-registry -- build --manifest program/methods/guest/Cargo.toml --bin registry --out "$OUT" --json > "$OUT.json"
ID=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["image_id"])' "$OUT.json")
mkdir -p "$REPO/artifacts"
cp "$OUT/registry.bin" "$REPO/artifacts/registry.bin"
echo "$ID" > "$REPO/artifacts/image_id.txt"
echo "image_id $ID"
ls -l "$REPO/artifacts/registry.bin"
