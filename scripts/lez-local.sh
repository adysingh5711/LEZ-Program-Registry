#!/usr/bin/env bash
# Local LEZ standalone sequencer + wallet, pinned tag (pins.env). Usage: lez-local.sh build|start|stop|status|reset
# State lives in $REPO/.lez/local (git-ignored): wallet home, sequencer home, pid, log. Never use another wallet home.
# Sequencer http://127.0.0.1:3040. Env: LEZ (clone), LEZ_BLOCK_TIMEOUT (default 2s).
# Structure adapted from field-study/scripts/lez-local.sh (v0.3.1).
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
. "$REPO/pins.env"
LEZ=${LEZ:-/Users/aditya/Dev/Hackathons/logos-works/logos-execution-zone-v0.4}
STATE=$REPO/.lez/local
HOME_SEQ=$STATE/sequencer_home
PIDF=$STATE/sequencer.pid
LOG=$STATE/sequencer.log
export LEE_WALLET_HOME_DIR=$STATE/wallet
export LEE_WALLET_PASSWORD=  # set but empty: unencrypted local dev wallet, no TTY prompt
SEQ_BIN=$LEZ/target/release/sequencer_service
WALLET_BIN=$LEZ/target/release/wallet
# Local Bedrock funding key from the LEZ Justfile (a public dev key, not a secret).
FUNDING_PK=2e03b2eff5a45478e7e79668d2a146cf2c5c7925bce927f2b1c67f2ab4fc0d26

alive() { [ -f "$PIDF" ] && kill -0 "$(cat "$PIDF")" 2>/dev/null; }

case "${1:-}" in
  build)
    [ "$(git -C "$LEZ" describe --tags 2>/dev/null)" = "$LEZ_TAG" ] || { echo "clone at $LEZ is not $LEZ_TAG" >&2; exit 1; }
    cd "$LEZ"
    cargo build --release --features standalone -p sequencer_service -p wallet
    ls -l "$SEQ_BIN" "$WALLET_BIN" ;;
  start)
    alive && { echo "already running (pid $(cat "$PIDF"))"; exit 0; }
    [ -x "$SEQ_BIN" ] || { echo "run: $0 build" >&2; exit 1; }
    mkdir -p "$STATE" "$LEE_WALLET_HOME_DIR"
    cd "$LEZ"
    if [ ! -f "$HOME_SEQ/sequencer_config.json" ]; then
      "$SEQ_BIN" setup "$HOME_SEQ" --config lez/sequencer/service/networks/local.json --funding-public-key "$FUNDING_PK" --create-channel
      # faster blocks than the tracked 15s
      sed -i.bak "s/\"block_create_timeout\": \"[0-9a-z]*\"/\"block_create_timeout\": \"${LEZ_BLOCK_TIMEOUT:-2s}\"/" "$HOME_SEQ/sequencer_config.json"
    fi
    [ -f "$LEE_WALLET_HOME_DIR/wallet_config.json" ] || cp lez/wallet/configs/debug/wallet_config.json "$LEE_WALLET_HOME_DIR/"
    RISC0_DEV_MODE=1 RUST_LOG=info,risc0_zkvm=warn,kameo=warn nohup "$SEQ_BIN" start "$HOME_SEQ" >"$LOG" 2>&1 &
    echo $! >"$PIDF"
    echo "started pid $(cat "$PIDF"), log $LOG; waiting for health"
    for _ in $(seq 60); do
      "$WALLET_BIN" check-health </dev/null >/dev/null 2>&1 && { echo "healthy"; exit 0; }
      alive || { echo "sequencer died, see $LOG" >&2; exit 1; }
      sleep 2
    done
    echo "not healthy after 120s, see $LOG" >&2; exit 1 ;;
  stop)
    if [ -f "$PIDF" ]; then kill "$(cat "$PIDF")" 2>/dev/null || true; rm -f "$PIDF"; fi
    pkill -f "sequencer_service start $HOME_SEQ" 2>/dev/null || true
    echo stopped ;;
  status) "$WALLET_BIN" check-health </dev/null ;;
  reset) "$0" stop; rm -rf "$STATE"; echo "reset: $STATE removed" ;;
  *) echo "usage: $0 build|start|stop|status|reset" >&2; exit 2 ;;
esac
