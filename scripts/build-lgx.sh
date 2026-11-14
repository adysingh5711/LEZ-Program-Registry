#!/usr/bin/env bash
# Build the portable .lgx of both modules, check them, copy them to dist/.
# Usage: scripts/build-lgx.sh [core|ui|all]   (default all)
# Nix sees only git-tracked files: `git add -N` new files first.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
what=${1:-all}
case $what in core | ui | all) ;; *) echo "usage: $0 [core|ui|all]" >&2; exit 2 ;; esac
mkdir -p dist

build() { # build <module dir name>
  local m=$1 link
  link=$PWD/dist/result-$m
  echo "== nix build $m (.#lgx-portable) =="
  (cd "modules/$m" && nix build --accept-flake-config .#lgx-portable --out-link "$link" -L)
  local lgx
  lgx=$(ls "$link"/*.lgx)
  python3 -I scripts/check-lgx-manifest.py "$lgx" "modules/$m/metadata.json"
  # The load check (dlopen + getConfig) runs on the variants this host can run: darwin on a Mac, the SCard link on Linux.
  [ "$m" = lez_registry ] && scripts/check-core-lgx.sh "$lgx"
  cp -f "$lgx" dist/  # -f: the store file is read-only, so a second copy would fail
  echo "built dist/$(basename "$lgx") sha256 $(shasum -a 256 "$lgx" | cut -d' ' -f1)"
}

[ "$what" = ui ] || build lez_registry
[ "$what" = core ] || build lez_registry_ui
