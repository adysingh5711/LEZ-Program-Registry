# Sourced by the local scripts: defaults for LEZ (clone of logos-execution-zone) and LOGOSCTL, so a fresh clone needs no
# edits. Explicit env wins; then the maintainer's shared checkout if it exists; else LEZ goes under .lez/src (scripts/demo.sh
# clones it there) and LOGOSCTL is looked up on PATH (CI installs it with nix, see .github/workflows/e2e.yml).
_LOCAL_LOGOS=${LOGOS_WORKS:-$HOME/Dev/Hackathons/logos-works}
_LOCAL_REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
if [ -z "${LEZ:-}" ]; then
  LEZ=$_LOCAL_LOGOS/logos-execution-zone-v0.4
  [ -d "$LEZ" ] || LEZ=$_LOCAL_REPO/.lez/src/logos-execution-zone
fi
if [ -z "${LOGOSCTL:-}" ]; then
  LOGOSCTL=$(command -v logosctl || true)
  [ -n "$LOGOSCTL" ] || LOGOSCTL=$_LOCAL_LOGOS/cairn-catalog-test/logoscore/bin/logosctl
fi
unset _LOCAL_LOGOS _LOCAL_REPO
# Sequencer RPC port (lez-local.sh listens there; Basecamp's own sequencer may already hold 3040). The CLI and the module are
# pointed at it by e2e-local.sh and cli-smoke.sh when it is not the default.
LEZ_RPC_PORT=${LEZ_RPC_PORT:-3040}
