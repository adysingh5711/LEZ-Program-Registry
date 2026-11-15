#!/usr/bin/env bash
# Evaluator demo: the whole LEZ program registry story on a real local sequencer and Logos Storage node.
# Runs from a fresh clone with no edits:  scripts/demo.sh        (about 15 minutes)
#                                          scripts/demo.sh --testnet   (read only, see below)
# It checks the prerequisites, builds what is missing, then runs scripts/e2e-local.sh as a narrated story: numbered
# headers, each naming the LP-0023 requirement numbers it proves and ending PASS, FAIL or SKIP (ADR-23), a summary
# table at the end, exit 1 on any FAIL, exit 2 on a missing prerequisite. Everything it starts is stopped on exit.
# Optional env: LEZ=<clone of logos-execution-zone at LEZ_TAG> (default: the shared clone if present, else cloned into
#   .lez/src), LOGOSCTL=<logosctl with storage_module>, E2E_MODULE_LGX=<dev-variant .lgx> (skips the nix build of the
#   Core Module; without nix and without it the Core Module step reports SKIP).
# --testnet: read only (resolve, list, search, verify) against the deployed registry in DEPLOYMENTS.md. Testnet 0.4 is
#   not public yet (D-3), so today it prints that and exits 0 with the steps marked SKIP.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"
. pins.env

TESTNET=
case "${1:-}" in
  "") ;;
  --testnet) TESTNET=1 ;;
  *) echo "usage: $0 [--testnet]" >&2; exit 2 ;;
esac

# ---- prerequisites -------------------------------------------------------------------------------------------------
MISSING=0
need() { echo "MISSING  $1"; echo "         install: $2"; MISSING=1; }
have() { echo "ok       $1"; }
echo "== prerequisites"
if command -v rustup >/dev/null; then
  have "rustup (toolchain $RUST_TOOLCHAIN from rust-toolchain.toml installs on first cargo run)"
else need "rustup / Rust toolchain" "curl https://sh.rustup.rs -sSf | sh"; fi
command -v git >/dev/null && have git || need git "https://git-scm.com/downloads"
command -v python3 >/dev/null && have python3 || need python3 "https://www.python.org/downloads/"
if [ -n "$TESTNET" ]; then
  : # reads only: no Docker, no ports, no local stack
else
  if docker info >/dev/null 2>&1; then have "Docker running"
  else need "Docker (running)" "install Docker Desktop or colima, then start it (needed for the reproducible build and verify)"; fi
  LOGOSCTL=${LOGOSCTL:-/Users/aditya/Dev/Hackathons/logos-works/cairn-catalog-test/logoscore/bin/logosctl}
  export LOGOSCTL
  if [ -x "$LOGOSCTL" ]; then have "logosctl ($LOGOSCTL)"
  else need "logosctl with storage_module" "build logoscore from https://github.com/logos-co/logos-logoscore-cli, then LOGOSCTL=/path/to/logosctl scripts/demo.sh"; fi
  for port in 3040 "${STORAGE_PORT:-18211}"; do
    if lsof -nP -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1; then
      need "free port $port" "stop what listens on it (a stale demo: scripts/storage-local.sh stop; scripts/lez-local.sh stop)"
    else have "port $port free"; fi
  done
  FREE_GB=$(df -Pk "$REPO" | awk 'NR==2 {print int($4 / 1048576)}')
  if [ "$FREE_GB" -ge 20 ]; then have "disk: ${FREE_GB} GB free"
  else need "20 GB free disk (have ${FREE_GB} GB)" "free some space: cargo targets and the builder image are large"; fi
fi
command -v nix >/dev/null && have "nix (Core Module built from source)" \
  || echo "optional  nix not found: the Core Module step runs only with E2E_MODULE_LGX=<.lgx>, else it reports SKIP"
[ "$MISSING" = 0 ] || { echo; echo "Prerequisites missing: install the items above and run again." >&2; exit 2; }

# ---- testnet: read only --------------------------------------------------------------------------------------------
if [ -n "$TESTNET" ]; then
  E2E_LABEL=DEMO-TESTNET
  . e2e/lib.sh
  step "build the CLI" 17 "The lez-registry command-line client, built from this checkout."
  cargo build -q -p lez-registry
  CLI=$REPO/target/debug/lez-registry
  TID=$(sed -n 's/^Testnet registry program ID: *//p' DEPLOYMENTS.md | head -1)
  if [ -z "$TID" ]; then
    for s in resolve list search verify; do
      step "testnet read-only: $s" 11,17 "Read only against the deployed testnet registry."
      skip "the testnet registry is not deployed yet: LEZ testnet 0.4 is not public (D-3). Run scripts/demo.sh for the local story."
    done
  else
    step "testnet read-only: list and search" 11,17 "Read only against the deployed testnet registry $TID."
    "$CLI" --network testnet list
    "$CLI" --network testnet search --name ""
    step "testnet read-only: resolve and verify" 6,13 "Resolve the registry's own entry, then rebuild its source and compare."
    "$CLI" --network testnet show "$TID"
    "$CLI" --network testnet verify "$TID" --no-git
  fi
  exit 0
fi

# ---- LEZ clone and binaries (sequencer and wallet) -----------------------------------------------------------------
if [ -z "${LEZ:-}" ]; then
  LEZ=/Users/aditya/Dev/Hackathons/logos-works/logos-execution-zone-v0.4
  [ -d "$LEZ" ] || LEZ=$REPO/.lez/src/logos-execution-zone
fi
export LEZ
if [ ! -d "$LEZ" ]; then
  echo "== cloning logos-execution-zone $LEZ_TAG into $LEZ"
  mkdir -p "$(dirname "$LEZ")"
  git clone --depth 1 --branch "$LEZ_TAG" "$LEZ_REPO" "$LEZ"
fi
if [ ! -x "$LEZ/target/release/wallet" ] || [ ! -x "$LEZ/target/release/sequencer_service" ]; then
  echo "== building the LEZ sequencer and wallet (first run only, takes a while)"
  scripts/lez-local.sh build
fi

# ---- the story -----------------------------------------------------------------------------------------------------
# e2e-local.sh stops the sequencer and the storage node on exit, whatever happens.
echo "LEZ program registry demo: every header names the LP-0023 requirements it proves, then PASS, FAIL or SKIP."
E2E_LABEL=DEMO E2E_DOCTOR=1 exec scripts/e2e-local.sh
