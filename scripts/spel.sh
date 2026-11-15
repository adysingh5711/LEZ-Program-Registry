#!/usr/bin/env bash
# Run stock SPEL at SPEL_REV (pins.conf). Builds it once into .lez/tools. Never patched. Usage: spel.sh <spel args>
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
. "$REPO/pins.conf"
TOOLS=$REPO/.lez/tools
BIN=$TOOLS/bin/spel
STAMP=$TOOLS/spel.rev
if [ ! -x "$BIN" ] || [ "$(cat "$STAMP" 2>/dev/null)" != "$SPEL_REV" ]; then
  cargo install --git https://github.com/logos-co/spel --rev "$SPEL_REV" spel --root "$TOOLS" --locked >&2
  echo "$SPEL_REV" > "$STAMP"
fi
exec "$BIN" "$@"
