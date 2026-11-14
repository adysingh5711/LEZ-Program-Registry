#!/usr/bin/env bash
# One version everywhere: both modules/*/metadata.json equal every crate version, and a v* tag
# (GITHUB_REF_NAME, or $1) equals them too.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"
crate_ver() { sed -n 's/^version = "\(.*\)"$/\1/p' "$1" | head -1; }
want=$(jq -r .version modules/lez_registry/metadata.json)
bad=0
check() { [ "$2" = "$want" ] || { echo "$1 is $2, expected $want (modules/lez_registry/metadata.json)" >&2; bad=1; }; }
check modules/lez_registry_ui/metadata.json "$(jq -r .version modules/lez_registry_ui/metadata.json)"
for f in program/registry_core sdk cli ffi modules/lez_registry/rust-lib; do check "$f/Cargo.toml" "$(crate_ver "$f/Cargo.toml")"; done
tag=${1:-${GITHUB_REF_NAME:-}}
case "$tag" in v*) [ "$tag" = "v$want" ] || { echo "tag $tag != v$want" >&2; bad=1; } ;; esac
[ "$bad" = 0 ] && echo "versions agree: $want"
exit "$bad"
