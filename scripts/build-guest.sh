#!/usr/bin/env bash
# Reproducible build of the registry guest in the pinned risc0 builder container (BUILDER_TAG in pins.env).
# Writes artifacts/registry.bin and artifacts/image_id.txt (hex, as the program loader computes it).
# Only the container output path is used: a host build or embed_methods() gives another image id.
# Needs Docker running and cargo-risczero (RISC0_VERSION).
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
. "$REPO/pins.env"
OUT=$REPO/.lez/build/registry-target
BIN=$OUT/riscv32im-risc0-zkvm-elf/docker/registry.bin
rm -rf "$OUT"   # clean build every time: stale binaries give stale image ids
CARGO_TARGET_DIR=$OUT RISC0_DOCKER_CONTAINER_TAG=$BUILDER_TAG \
  cargo risczero build --manifest-path "$REPO/program/methods/guest/Cargo.toml"
[ -f "$BIN" ] || { echo "missing $BIN" >&2; exit 1; }
mkdir -p "$REPO/artifacts"
cp "$BIN" "$REPO/artifacts/registry.bin"
# r0vm --id is risc0's compute_image_id on the binary (the loader's rule: F9).
r0vm --id --elf "$REPO/artifacts/registry.bin" | tr -d '[:space:]' | tr 'A-F' 'a-f' > "$REPO/artifacts/image_id.txt"
echo "image_id $(cat "$REPO/artifacts/image_id.txt")"
ls -l "$REPO/artifacts/registry.bin"
