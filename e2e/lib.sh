#!/usr/bin/env bash
# Helpers for scripts/e2e-local.sh (source it). Each step names the LP-0023 requirement numbers it proves
# (docs/ideation/plan.md section 6, ADR-23) and ends as PASS, FAIL or SKIP. A summary table prints at exit,
# and the exit code is 1 when any step failed (or the script died inside a step).
#   step "name" "26,4" ["story"]   open a numbered step (closes the one before); the optional story is printed under the header
#   E2E_LABEL=DEMO          word in the final line ("DEMO: PASS"), default E2E
#   skip "why"              mark the open step SKIP (missing optional tool): never PASS
#   assert_eq what want got
#   assert_fails what cmd...   passes when cmd exits non-zero; its output is left in $E2E_OUT
#   assert_match what regex text
#   assert_no_match what regex text
#   e2e_cleanup() defined by the caller runs at exit, before the table.
set -eEuo pipefail
E2E_ROWS=() E2E_CUR= E2E_REQ= E2E_STATE= E2E_OUT= E2E_N=0

e2e_close() {
  [ -z "$E2E_CUR" ] || E2E_ROWS+=("${E2E_STATE:-PASS}|$E2E_REQ|$E2E_CUR")
  E2E_CUR= E2E_STATE=
}
step() {
  e2e_close; E2E_N=$((E2E_N + 1)); E2E_CUR=$1 E2E_REQ=${2:-} E2E_STATE=
  echo; echo "== $E2E_N. $1  [LP-0023 req ${2:-none}]"
  [ -z "${3:-}" ] || echo "   $3"
}
skip() { E2E_STATE=SKIP; echo "SKIP: $*"; }
bad() { E2E_STATE=FAIL; echo "FAIL: $*" >&2; exit 1; }
assert_eq() { [ "$2" = "$3" ] || bad "$1: want '$2', got '$3'"; echo "ok   $1: $3"; }
assert_match() { printf '%s' "$3" | grep -Eq -- "$2" || bad "$1: '$2' not in: $3"; echo "ok   $1"; }
assert_no_match() { ! printf '%s' "$3" | grep -Eq -- "$2" || bad "$1: '$2' found in: $3"; echo "ok   $1"; }
assert_fails() {
  local what=$1; shift
  local rc=0
  E2E_OUT=$("$@" 2>&1) || rc=$?
  echo "$E2E_OUT"
  [ "$rc" != 0 ] || bad "$what: expected a non-zero exit"
  echo "ok   $what: refused (exit $rc)"
}

e2e_exit() {
  local rc=$?
  trap - EXIT ERR
  [ "$rc" = 0 ] || E2E_STATE=FAIL
  e2e_close
  if declare -F e2e_cleanup >/dev/null; then e2e_cleanup || true; fi
  echo; echo "== summary"
  printf '%-5s %-10s %s\n' RESULT REQ STEP
  local row nfail=0
  for row in "${E2E_ROWS[@]}"; do
    IFS='|' read -r s r n <<<"$row"
    printf '%-5s %-10s %s\n' "$s" "$r" "$n"
    [ "$s" != FAIL ] || nfail=$((nfail + 1))
  done
  [ "$nfail" = 0 ] || rc=1
  [ "$rc" = 0 ] && echo "${E2E_LABEL:-E2E}: PASS" || echo "${E2E_LABEL:-E2E}: FAIL"
  exit "$rc"
}
trap e2e_exit EXIT
