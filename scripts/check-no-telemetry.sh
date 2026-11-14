#!/usr/bin/env bash
# No-telemetry guard (Req 20). Fails on:
#   1. a telemetry crate named in any Cargo.toml dependency line or Cargo.lock package,
#   2. a known analytics host in *.rs / *.qml / *.nix sources.
# Checks tracked and untracked-but-not-ignored files. Prints each hit. Usage: scripts/check-no-telemetry.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# ponytail: fixed deny-lists; extend them when a new analytics vendor shows up.
CRATES='sentry|sentry-[a-z0-9_-]+|segment|posthog|posthog-[a-z0-9_-]+|opentelemetry-otlp|datadog|datadog-[a-z0-9_-]+|mixpanel[a-z0-9_-]*'
HOSTS='sentry\.io|segment\.(io|com)|posthog\.com|mixpanel\.com|datadoghq\.com|google-analytics\.com|googletagmanager\.com|plausible\.io|amplitude\.com|hotjar\.com|fullstory\.com|bugsnag\.com|newrelic\.com|matomo|clarity\.ms'
# opentelemetry-otlp is an inert transitive dependency of the pinned LEZ stack (logos-blockchain-tracing,
# reached through the wallet). None of our crates names it or initialises it. It may stay in a lockfile
# only while logos-blockchain-tracing is there too; naming it in a Cargo.toml still fails.
files() { git ls-files --cached --others --exclude-standard "$@"; }
bad=0
while IFS= read -r f; do
  if grep -nE "^[[:space:]]*($CRATES)[[:space:]]*(=|\.)|^\[[a-z.-]*dependencies\.($CRATES)\]" "$f" /dev/null; then echo "telemetry crate in $f" >&2; bad=1; fi
done < <(files '*Cargo.toml')
while IFS= read -r f; do
  crates=$CRATES
  grep -q '^name = "logos-blockchain-tracing"' "$f" && crates=${CRATES/opentelemetry-otlp|/}
  if grep -nE "^name = \"($crates)\"" "$f" /dev/null; then echo "telemetry crate in $f" >&2; bad=1; fi
done < <(files '*Cargo.lock')
while IFS= read -r f; do
  if grep -nEi "$HOSTS" "$f" /dev/null; then echo "analytics host in $f" >&2; bad=1; fi
done < <(files '*.rs' '*.qml' '*.nix')
[ "$bad" = 0 ] && echo "no telemetry found"
exit "$bad"
