#!/usr/bin/env bash
# Local Logos Storage node (storage_module 3.1.1 inside a logoscore/logosctl daemon). Data under .lez/storage.
# Usage: scripts/storage-local.sh start|stop|status
# Override the binary with LOGOSCTL=/path/to/logosctl (needs a build that bundles storage_module).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
S="$ROOT/.lez/storage"
export LOGOSCTL_CONFIG_DIR="$S/ctl"
. "$ROOT/scripts/local-env.sh"
PORT="${STORAGE_PORT:-18211}"
call() { "$LOGOSCTL" call storage_module "$@"; }
up() { "$LOGOSCTL" status >/dev/null 2>&1; }
running() { up && call isRunning 2>/dev/null | grep -q '"result":true'; }

case "${1:-}" in
start)
  [[ -x "$LOGOSCTL" ]] || { echo "logosctl not found: $LOGOSCTL" >&2; exit 1; }
  mkdir -p "$S/data"
  # single node on loopback: enough for local put/get; fetching from other nodes needs a bootstrap SPR.
  # No `network` and no `bootstrap-node`: since storage_module 3.1 that means no bootstrap (`no-bootstrap-node` is gone).
  printf '{"data-dir":"%s","nat":"extip:127.0.0.1","listen-port":%s,"log-level":"INFO"}\n' "$S/data" "$PORT" > "$S/config.json"
  up || "$LOGOSCTL" -D -d >/dev/null
  if ! running; then
    # init may only run once per daemon; a failure here after a restart-less re-start is fine if the node is already configured
    call init "@$S/config.json" >/dev/null
    call start | grep -q '"result":true'
    for _ in $(seq 30); do running && break; sleep 1; done
  fi
  running && echo "storage node up (data $S/data, port $PORT)" || { echo "storage node did not start; see $S/ctl/logs/daemon.log" >&2; exit 1; }
  ;;
stop)
  up || { echo "storage daemon not running"; exit 0; }
  call stop >/dev/null 2>&1 || true; sleep 1
  "$LOGOSCTL" daemon stop >/dev/null 2>&1 || "$LOGOSCTL" stop >/dev/null 2>&1 || true
  echo "storage daemon stopped"
  ;;
status)
  if running; then echo "running"; else up && echo "daemon up, node not running" || echo "stopped"; fi
  ;;
*) echo "usage: $0 start|stop|status" >&2; exit 2 ;;
esac
