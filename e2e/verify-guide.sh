#!/usr/bin/env bash
# Runs the steps of docs/verify.md on two programs on the local stack: the registry itself and the hello fixture.
# For each: build, deploy that exact .bin, build --archive, write lez-registry.toml, apply --dry-run, apply, apply again,
# verify. Then the failure paths that are cheap: BuildFailed (missing builder tar) and SourceUnavailable (storage down).
# Takes about 15 minutes. Needs what scripts/demo.sh needs (Docker, logosctl with storage_module, built LEZ wallet and
# sequencer). Uses only the wallet in .lez/local and a throwaway config under .lez/guide. Stops what it starts.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"
. pins.conf
. e2e/lib.sh
. scripts/local-env.sh
E2E_LABEL=VERIFY-GUIDE
G=$REPO/.lez/guide
export LEE_WALLET_HOME_DIR=$REPO/.lez/local/wallet LEE_WALLET_PASSWORD=
export XDG_CONFIG_HOME=$G/config XDG_CACHE_HOME=$G/cache LOGOSCTL LOGOSCTL_CONFIG_DIR=$REPO/.lez/storage/ctl
W=$LEZ/target/release/wallet
wallet() { "$W" "$@" </dev/null; }
j() { python3 -c "import sys,json; d=json.load(sys.stdin); print($1)"; }

e2e_cleanup() {
  [ -z "${E2E_KEEP_STACK:-}" ] || return 0
  scripts/storage-local.sh stop || true
  scripts/lez-local.sh stop || true
}

step "preconditions"
[ -x "$W" ] || bad "wallet not built at $W: scripts/lez-local.sh build"
docker info >/dev/null 2>&1 || bad "Docker is not running"
[ -x "$LOGOSCTL" ] || bad "logosctl not found: $LOGOSCTL"

step "start the stack from a stopped state"
scripts/storage-local.sh stop >/dev/null 2>&1 || true
scripts/lez-local.sh reset
rm -rf "$REPO/.lez/storage/data" "$REPO/.lez/storage/ctl" "$G"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
scripts/lez-local.sh start
scripts/storage-local.sh start
assert_eq "storage node" running "$(scripts/storage-local.sh status)"

step "build the CLI and deploy the registry"
cargo build -q -p lez-registry
CLI=$REPO/target/debug/lez-registry
REGP=$(scripts/deploy.sh local | grep '^PROGRAM_ID=' | tail -1); REGP=${REGP#PROGRAM_ID=}
[ -n "$REGP" ] || bad "registry deploy printed no PROGRAM_ID"
AUTHOR=$(wallet account list 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | while read -r a; do
  wallet account get --account-id "$a" 2>&1 | grep -q 'Balance [1-9]' && { echo "${a#Public/}"; break; }; done)
[ -n "$AUTHOR" ] || bad "no funded account in the local wallet"

# guide NAME SRC MANIFEST BIN IDL COMMIT PROGRAM_ID WANT_ID
# SRC is a git checkout. The manifest and the toml follow docs/verify.md.
guide() {
  local name=$1 src=$2 manifest=$3 bin=$4 idl=$5 commit=$6 p=$7 want=$8
  local toml=$G/$name.toml
  step "$name: archive of the commit (docs/verify.md step 5)"
  local a cid sha
  a=$("$CLI" --json build --archive --src "$src" --commit "$commit" --manifest "$manifest" --bin "$bin")
  cid=$(echo "$a" | j "d['cid']"); sha=$(echo "$a" | j "d['sha256']")
  assert_eq "archive sha256 length" 64 "${#sha}"
  step "$name: lez-registry.toml, apply --dry-run, apply, apply again (steps 6 and 7)"
  cp "$idl" "$G/$name.idl.json"
  cat >"$toml" <<T
program = "$p"
name = "guide-$name-$(date +%s)"
version = "0.1.0"
author_label = "verify guide"
description = "entry written by e2e/verify-guide.sh"
tags = ["guide"]
idl = "$name.idl.json"
source_url = "https://example.invalid/$name"
commit = "$(git -C "$src" rev-parse "$commit")"
source_archive = "$cid"
source_sha256 = "$sha"

[build]
builder = "$BUILDER_TAG"
manifest_path = "$manifest"
bin = "$bin"
T
  local out
  out=$("$CLI" apply -f "$toml" --author "$AUTHOR" --dry-run); echo "$out"
  assert_match "dry run plans a register" '^register:' "$out"
  out=$("$CLI" apply -f "$toml" --author "$AUTHOR"); echo "$out"
  assert_match "apply registers" 'applied' "$out"
  out=$("$CLI" apply -f "$toml" --author "$AUTHOR"); echo "$out"
  assert_match "second apply" '^up to date:' "$out"
  step "$name: CI without keys: idl push and apply --dry-run, then verify with the network off (step 8)"
  # CI without keys (docs/verify.md): build ran in step 3; here idl push and a dry run that sends nothing.
  out=$("$CLI" idl push "$G/$name.idl.json"); echo "$out"
  assert_match "idl push prints a cid" '^cid ' "$out"
  out=$("$CLI" apply -f "$toml" --author "$AUTHOR" --dry-run); echo "$out"
  assert_match "dry run after apply" '^up to date:' "$out"
  local rc=0
  out=$("$CLI" --offline verify "$p" --elf) || rc=$?
  echo "$out"
  assert_eq "verify exit code" 0 "$rc"
  assert_eq "verdict" Match "$(echo "$out" | head -1)"
  assert_match "deployed ELF compared" 'deployed ELF  identical to the rebuild' "$out"
  assert_match "source came from the archive" 'source        Logos Storage archive' "$out"
  assert_match "mark written" 'local mark    written' "$out"
  assert_match "show reports the mark" 'local mark   verified' "$("$CLI" show "$p")"
  echo "$name: Match"
}

# ---- program 1: the registry (its guest is its own workspace, ADR-25) ----
step "registry: build (docs/verify.md step 3)"
REG_OUT=$G/registry-out
B=$("$CLI" --json build --src "$REPO" --manifest program/methods/guest/Cargo.toml --bin registry --out "$REG_OUT")
assert_eq "image id equals artifacts/image_id.txt" "$(cat artifacts/image_id.txt)" "$(echo "$B" | j "d['image_id']")"
guide registry "$REPO" program/methods/guest/Cargo.toml registry idl/registry.json HEAD "$REGP" "$(cat artifacts/image_id.txt)"

# ---- program 2: the hello fixture, copied to its own git repository ----
step "hello: copy the fixture to its own repository and build (step 3)"
H=$G/hello-src
cp -R e2e/fixtures/hello "$H"
git -C "$H" init -q && git -C "$H" add -A && git -C "$H" -c user.name=guide -c user.email=guide@example.invalid commit -qm hello
HB=$("$CLI" --json build --src "$H" --manifest Cargo.toml --bin hello --out "$G/hello-out")
HID=$(echo "$HB" | j "d['image_id']")
echo "hello image id $HID"
step "hello: deploy that exact .bin (step 4)"
HP=$(HELLO_BIN=$G/hello-out/hello.bin scripts/deploy-fixture.sh | tee "$G/hello-deploy.log" | grep '^PROGRAM_ID=' | tail -1); HP=${HP#PROGRAM_ID=}
[ -n "$HP" ] || bad "hello deploy printed no PROGRAM_ID"
assert_eq "chain image id equals the build" "$HID" "$(sed -n 's/^IMAGE_ID=//p' "$G/hello-deploy.log" | tail -1)"
guide hello "$H" Cargo.toml hello e2e/fixtures/hello/idl.json HEAD "$HP" "$HID"

# ---- failure paths ----
step "BuildFailed: --builder-local points at a missing tar"
rc=0; out=$("$CLI" verify "$HP" --builder-local "$G/missing.tar") || rc=$?
echo "$out" | head -3
assert_eq "exit code" 1 "$rc"
assert_eq "verdict" BuildFailed "$(echo "$out" | head -1)"
step "SourceUnavailable: the storage node is stopped"
scripts/storage-local.sh stop
rc=0; out=$("$CLI" --offline verify "$HP") || rc=$?
echo "$out" | head -3
assert_eq "exit code" 1 "$rc"
assert_eq "verdict" SourceUnavailable "$(echo "$out" | head -1)"
