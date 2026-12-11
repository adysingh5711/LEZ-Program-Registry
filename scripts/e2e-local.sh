#!/usr/bin/env bash
# End-to-end run of the registry on a real local standalone sequencer and a real Logos Storage node (Req 26).
# Starts from a stopped state: resets the sequencer state, starts the sequencer and the storage node, deploys the
# registry and the hello fixture, registers (registry in itself, fixture deployer entry, a third-party entry by a
# second account) and reads the Core Module's IDL path through storage_module in the same daemon.
# Every step names the LP-0023 requirement numbers it proves and ends PASS, FAIL or SKIP (e2e/lib.sh, ADR-23).
# Exits non-zero on the first failed assertion. Everything it starts is stopped on exit.
# Needs: Docker (fixture build, skipped when built), logosctl with storage_module (scripts/storage-local.sh), cargo.
# The module step also needs nix (it builds modules/lez_registry .#lgx) or E2E_MODULE_LGX=<a dev-variant .lgx>.
# Only the wallet in .lez/local and the throwaway config and cache under .lez/e2e are used.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"
. pins.conf
. e2e/lib.sh
. scripts/local-env.sh
E2E=$REPO/.lez/e2e
export LEE_WALLET_HOME_DIR=$REPO/.lez/local/wallet LEE_WALLET_PASSWORD=
REAL_XDG_CACHE_HOME=${XDG_CACHE_HOME:-$HOME/.cache}
export XDG_CONFIG_HOME=$E2E/config XDG_CACHE_HOME=$E2E/cache
export LOGOSCTL
export LOGOSCTL_CONFIG_DIR=$REPO/.lez/storage/ctl
W=$LEZ/target/release/wallet
wallet() { "$W" "$@" </dev/null; }
j() { python3 -c "import sys,json; d=json.load(sys.stdin); print($1)"; }

e2e_cleanup() {
  [ -z "${E2E_KEEP_STACK:-}" ] || { echo "E2E_KEEP_STACK set: sequencer and storage node left running"; return 0; }
  scripts/storage-local.sh stop || true
  scripts/lez-local.sh stop || true
}

step "preconditions" 26
[ -x "$W" ] || bad "wallet not built at $W: scripts/lez-local.sh build"
docker info >/dev/null 2>&1 || bad "Docker is not running (fixture build and verify need it)"
[ -x "$LOGOSCTL" ] || bad "logosctl not found: $LOGOSCTL"
[ -f artifacts/registry.bin ] || bad "missing artifacts/registry.bin: scripts/build-guest.sh"

step "start the stack from a stopped state (sequencer, storage node)" 26,3 "A real standalone LEZ sequencer and a real Logos Storage node, both started from scratch on this machine."
scripts/storage-local.sh stop >/dev/null 2>&1 || true
scripts/lez-local.sh reset
rm -rf "$REPO/.lez/storage/data" "$REPO/.lez/storage/ctl" "$E2E"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$E2E/module-cache"
scripts/lez-local.sh start
# The daemon is started from here, so the module inside it reads this config and cache, never the user's.
XDG_CACHE_HOME=$E2E/module-cache scripts/storage-local.sh start
assert_eq "storage node" running "$(scripts/storage-local.sh status)"

step "build the CLI" 17 "The lez-registry command-line client, built from this checkout."
cargo build -q -p lez-registry
CLI=$REPO/target/debug/lez-registry
"$CLI" --help | grep -q '^  register ' || bad "CLI has no register command"

step "deploy the registry through the program loader" 1,39 "The registry is an ordinary LEZ program, deployed with the stock loader (no special chain support). Then doctor checks the setup."
REGP=$(scripts/deploy.sh local | grep '^PROGRAM_ID=' | tail -1); REGP=${REGP#PROGRAM_ID=}
[ -n "$REGP" ] || bad "registry deploy printed no PROGRAM_ID"
echo "registry program $REGP"
# A sequencer on another port (LEZ_RPC_PORT): the CLI's saved config names it. Written after the deploy, which saves registry_id.
[ "$LEZ_RPC_PORT" = 3040 ] || "$CLI" config set sequencer_url "http://127.0.0.1:$LEZ_RPC_PORT" >/dev/null
# doctor needs the stack and the registry, so it runs here: after the build, once there is something to check
[ -z "${E2E_DOCTOR:-}" ] || "$CLI" doctor || echo "(doctor reported problems above; the story goes on)"

step "deploy the fixture program F" 26
FIX=$(scripts/deploy-fixture.sh | grep '^PROGRAM_ID=' | tail -1); P=${FIX#PROGRAM_ID=}
[ -n "$P" ] || bad "fixture deploy printed no PROGRAM_ID"
echo "fixture program $P"

# The first funded account paid for both deploys: it is the deployer of the registry and of F.
AUTHOR=$(wallet account list 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | while read -r a; do
  wallet account get --account-id "$a" 2>&1 | grep -q 'Balance [1-9]' && { echo "${a#Public/}"; break; }; done)
[ -n "$AUTHOR" ] || bad "no funded account in the local wallet"
echo "deployer/author $AUTHOR"

step "registry registers itself: IDL on Logos Storage and a source archive" 1,10,12,25 "The registry lists itself: IDL published on Logos Storage, source archive pinned for verification."
GUEST=(--manifest program/methods/guest/Cargo.toml --bin registry)
A=$("$CLI" --json build --archive --src "$REPO" --commit HEAD "${GUEST[@]}"); echo "$A"
ASHA=$(echo "$A" | j "d['sha256']"); ACID=$(echo "$A" | j "d['cid']")
assert_eq "archive sha256 length" 64 "${#ASHA}"
OUT=$("$CLI" --json register --program "$REGP" --author "$AUTHOR" --name "lez-registry-e2e" --version 0.1.0 \
  --description "the registry's own entry" --author-label e2e --tag registry --idl idl/registry.json \
  --source-url https://example.invalid/registry --commit "$(git rev-parse HEAD)" \
  --source-archive "$ACID" --source-sha256 "$ASHA" --builder "$BUILDER_TAG" --manifest "${GUEST[1]}" --bin registry)
echo "$OUT"
assert_eq "register effect" applied "$(echo "$OUT" | j "d['effect']")"
S=$("$CLI" --json show "$REGP")
assert_eq "self entry" "lez-registry-e2e deployer available" "$(echo "$S" | j "d['name']+' '+d['kind']+' '+d['idl']['status']")"
"$CLI" idl check "$REGP" --file idl/registry.json | grep -q '^match' || bad "published IDL does not match its on-chain hash"

step "deployer entry for F, signed by its deployer" 2,4,5,12 "A program author registers their program F, signing with F's own deployer key."
FNAME=hello-e2e-$(date +%s)
OUT=$("$CLI" --json register --program "$P" --author "$AUTHOR" --name "$FNAME" --version 0.1.0 --description "e2e fixture" \
  --author-label e2e --tag fixture --idl e2e/fixtures/hello/idl.json --source-url https://example.invalid/hello --commit 0123abc)
echo "$OUT"
assert_eq "register effect" applied "$(echo "$OUT" | j "d['effect']")"
S=$("$CLI" --json show "$P")
assert_eq "F entry" "$FNAME 0.1.0 deployer 0" "$(echo "$S" | j "d['name']+' '+d['version']+' '+d['kind']+' '+str(d['revision'])")"
assert_eq "F author" "$AUTHOR" "$(echo "$S" | j "d['author']")"
assert_eq "F idl" available "$(echo "$S" | j "d['idl']['status']")"

step "a second account registers a third-party entry about F" 4,5 "Anyone else can add a clearly labelled third-party entry about F; it never replaces the deployer's."
SECOND=$(wallet account new public --label "e2e-second-$(date +%s)" 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | head -1); SECOND=${SECOND#Public/}
[ -n "$SECOND" ] || bad "could not create the second account"
wallet auth-transfer send --from "Public/$AUTHOR" --to "Public/$SECOND" --amount 20000000 >/dev/null
for _ in $(seq 30); do wallet account get --account-id "Public/$SECOND" 2>&1 | grep -q 'Balance [1-9]' && break; sleep 1; done
wallet account get --account-id "Public/$SECOND" 2>&1 | grep -q 'Balance [1-9]' || bad "second account was not funded"
echo "third-party author $SECOND"
OUT=$("$CLI" --json register --third-party --program "$P" --author "$SECOND" --name "$FNAME-fork" --version 0.0.1 \
  --description "a third party's claim about F" --author-label second --tag fork --idl e2e/fixtures/hello/idl.json \
  --source-url https://example.invalid/hello-fork --commit 4567def)
echo "$OUT"
assert_eq "register effect" applied "$(echo "$OUT" | j "d['effect']")"
"$CLI" sync --full >/dev/null
assert_eq "third-party entry in the index" 1 \
  "$("$CLI" --json search --author "$SECOND" | j "sum(1 for e in d['entries'] if e['program']=='$P' and e['kind']=='third-party')")"

step "Core Module: getIdl through storage_module inside logoscore" 16,10,18,24
# ModuleBlobs (modules/lez_registry/rust-lib/src/storage.rs) calls storage_module in the module host. The module is
# loaded into the daemon that is the storage node, with a cache of its own, so the IDL bytes can only come from storage.
LGX=${E2E_MODULE_LGX:-}
if [ -z "$LGX" ] && command -v nix >/dev/null; then
  # nix keeps its fetch cache in XDG_CACHE_HOME: use the real one, the throwaway e2e cache is wiped every run.
  (cd modules/lez_registry && XDG_CACHE_HOME=${REAL_XDG_CACHE_HOME:-$HOME/.cache} nix build --accept-flake-config .#lgx --out-link "$REPO/.lez/build/result-core-dev") >/dev/null
  LGX=$(ls "$REPO"/.lez/build/result-core-dev/*.lgx)
fi
if [ -z "$LGX" ]; then
  skip "no nix and no E2E_MODULE_LGX: the Core Module cannot be built"
else
  "$LOGOSCTL" package install --file "$LGX" -y >/dev/null
  "$LOGOSCTL" module load lez_registry | grep -q '"status":"ok"' || bad "lez_registry did not load in the daemon"
  mcall() { "$LOGOSCTL" call lez_registry "$@" | j "d['result']"; }
  C=$(mcall setConfig "{\"sequencer_url\":\"http://127.0.0.1:$LEZ_RPC_PORT\",\"registry_id\":\"$REGP\"}")
  assert_match "setConfig" "$REGP" "$C"
  # The module reads the live chain by itself (no storage involved): metadata, kind and the third-party count.
  R=$(mcall resolveProgram "{\"program\":\"$P\"}")
  assert_eq "module resolveProgram" "$FNAME deployer 1 live" "$(echo "$R" | j "d['entry']['name']+' '+d['kind']+' '+str(d['third_party_count'])+' '+d['source']")"
  # getIdl: the bytes must come through storage_module (fresh cache, IDL held only by the node).
  rm -rf "$E2E/module-cache/lez-registry/blobs"
  G=$(mcall getIdl "{\"program\":\"$P\"}"); echo "$G" | cut -c1-300
  assert_eq "module getIdl status" available "$(echo "$G" | j "d['idl']['status']")"
  assert_eq "module getIdl content" hello "$(echo "$G" | j "d['idl']['idl']['name']")"
  # The module writes the bytes it downloaded to its cache only after its hash check. Hash them here, on our own,
  # against the hash on chain (read by the CLI).
  WANT=$("$CLI" --json idl get "$P" | j "d['sha256']")
  F=$E2E/module-cache/lez-registry/blobs/$WANT
  [ -f "$F" ] || bad "the module cached no IDL at $F"
  assert_eq "sha256 of the IDL bytes fetched by the module = on-chain idl_sha256" "$WANT" "$(shasum -a 256 "$F" | cut -d' ' -f1)"
  "$LOGOSCTL" module unload lez_registry >/dev/null || true
  "$LOGOSCTL" package remove lez_registry -y >/dev/null 2>&1 || true
fi

step "update by the fixture's author gives revision 1" 8,17 "The author patches their entry; the revision counter moves to 1."
OUT=$("$CLI" --json update --program "$P" --author "$AUTHOR" --version 0.2.0 --description "e2e fixture, updated")
echo "$OUT"
assert_eq "update effect" applied "$(echo "$OUT" | j "d['effect']")"
S=$("$CLI" --json show "$P")
assert_eq "F after update" "$FNAME 0.2.0 deployer 1" "$(echo "$S" | j "d['name']+' '+d['version']+' '+d['kind']+' '+str(d['revision'])")"

step "the second account cannot update F's deployer entry (NotAuthor)" 8,5
# The SDK stops this at the wallet simulation (ADR-17): nothing is sent, the CLI prints the reason and exits non-zero.
assert_fails "second account updates F's deployer entry" "$CLI" update --program "$P" --author "$SECOND" --version 9.9.9
assert_match "refusal reason" "only the entry's author can apply this" "$E2E_OUT"
# The guest's refusal is a panic inside the simulator: its text must not reach the terminal, only the clean error.
assert_no_match "no panic text in a refusal" 'panicked' "$E2E_OUT"
assert_eq "F entry unchanged" "0.2.0 1" "$("$CLI" --json show "$P" | j "d['version']+' '+str(d['revision'])")"

step "discovery: list and search" 11,17 "Browse every entry, or search by name and by author."
"$CLI" sync --full >/dev/null
assert_eq "list --json entries" 3 "$("$CLI" --json list | j "len(d['entries'])")"
assert_eq "search --name finds F" 1 \
  "$("$CLI" --json search --name "$FNAME" | j "sum(1 for e in d['entries'] if e['program']=='$P' and e['kind']=='deployer')")"
assert_eq "search --author finds the third-party entry" 1 \
  "$("$CLI" --json search --author "$SECOND" | j "sum(1 for e in d['entries'] if e['program']=='$P' and e['kind']=='third-party')")"

step "unauthorised deployer entry is rejected" 7,5 "A stranger tries to register as F's deployer without F's key: refused by the CLI, by the wallet simulation, and by the chain itself."
# Mallory, a third account, claims to be F's deployer without F's key. A reverted transaction is charged its whole fee
# reserve (~80M on LEZ v0.4.1, ~16M on rc3) and the SDK sends twice on NotApplied, so she is funded for two forced sends plus her third-party entry.
MALLORY=$(wallet account new public --label "e2e-mallory-$(date +%s)" 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | head -1); MALLORY=${MALLORY#Public/}
[ -n "$MALLORY" ] || bad "could not create the third account"
wallet auth-transfer send --from "Public/$AUTHOR" --to "Public/$MALLORY" --amount 500000000 >/dev/null
for _ in $(seq 30); do wallet account get --account-id "Public/$MALLORY" 2>&1 | grep -q 'Balance [1-9]' && break; sleep 1; done
wallet account get --account-id "Public/$MALLORY" 2>&1 | grep -q 'Balance [1-9]' || bad "mallory was not funded"
echo "mallory $MALLORY"
MAL=(register --program "$P" --author "$MALLORY" --name "$FNAME-mallory" --version 6.6.6 --description "unauthorised claim on F"
     --author-label mallory --tag mallory --idl e2e/fixtures/hello/idl.json --source-url https://example.invalid/mallory --commit 0badc0d)
f_entry() { "$CLI" --json show "$P" | j "d['name']+' '+d['version']+' '+d['author']+' '+str(d['revision'])"; }
F_BEFORE=$(f_entry)
assert_eq "F entry before" "$FNAME 0.2.0 $AUTHOR 1" "$F_BEFORE"
# 1. Normal path: refused before anything is sent. The local wallet also holds F's key (it deployed F), so the SDK key
# check passes and the wallet simulation refuses on the taken slot; a wallet without F's key stops at the key check.
assert_fails "mallory registers F as deployer" "$CLI" "${MAL[@]}"
assert_match "refused before sending" 'already has a registered entry|program account key' "$E2E_OUT"
assert_no_match "no panic text" 'panicked' "$E2E_OUT"
# 2. Same transaction past the key check, as a dry run: the wallet simulation refuses with Unauthorized, nothing is sent.
assert_fails "wallet simulation of mallory's deployer entry" "$CLI" "${MAL[@]}" --force-send --dry-run
assert_match "simulation reason is Unauthorized" 'you do not control this program' "$E2E_OUT"
assert_no_match "no panic text" 'panicked' "$E2E_OUT"
assert_eq "F entry after the refused simulation" "$F_BEFORE" "$(f_entry)"
# 3. Hidden --force-send: past the key check and the simulation, so the transaction reaches the chain. The chain gives the
# client no error (spike T5), so the proof is the read-back: effect not applied (exit 3) and F unchanged.
RC=0; FORCED=$("$CLI" --json "${MAL[@]}" --force-send 2>"$E2E/force-send.err") || RC=$?
echo "$FORCED"; cat "$E2E/force-send.err"
assert_eq "forced send exit code (not applied)" 3 "$RC"
assert_eq "forced send effect" "not applied" "$(echo "$FORCED" | j "d['effect']")"
assert_no_match "no panic text" 'panicked' "$(cat "$E2E/force-send.err")"
assert_eq "F entry unchanged after the forced send" "$F_BEFORE" "$(f_entry)"
# 4. Mallory's own third-party entry about F is allowed.
OUT=$("$CLI" --json register --third-party "${MAL[@]:1}")
echo "$OUT"
assert_eq "third-party register effect" applied "$(echo "$OUT" | j "d['effect']")"
"$CLI" sync --full >/dev/null
assert_eq "mallory's entry is third-party" "$FNAME-mallory third-party" \
  "$("$CLI" --json search --author "$MALLORY" | j "' '.join(e['name']+' '+e['kind'] for e in d['entries'] if e['program']=='$P')")"
assert_eq "F entry still unchanged" "$F_BEFORE" "$(f_entry)"

step "verify: the registry rebuilds to Match" 6,13,17 "Rebuild the registry from its archived source in the pinned container and compare with the chain."
# The registry's own entry carries the source archive and builder from the self-registration step.
V=$("$CLI" --json verify "$REGP" --no-git); echo "$V"
assert_eq "verify verdict" Match "$(echo "$V" | j "d['verdict']")"

step "verify: recorded failed verdicts are visible (CLI show, verify --json, Core Module)" 6,13 "A failed verify is kept on this machine and read back by show and by the Core Module; a later match replaces it; a run that concludes nothing never erases a match."
# Same entry (the registry's own), three claims. No docker until the one Match: a wrong archive SHA-256 fails before any build.
ZERO=$(printf '0%.0s' $(seq 64))
upd() { "$CLI" --json update --program "$REGP" --author "$AUTHOR" --source-archive "$1" --source-sha256 "$2" >/dev/null; }
vjson() { "$CLI" --json verify "$REGP" --no-git 2>/dev/null || true; }
sjson() { "$CLI" --json show "$REGP"; }
# The Core Module is loaded once for this step (same lgx as the Core Module step); it is the daemon that is the storage node.
CORE=
if [ -n "${LGX:-}" ]; then
  "$LOGOSCTL" package install --file "$LGX" -y >/dev/null
  "$LOGOSCTL" module load lez_registry | grep -q '"status":"ok"' || bad "lez_registry did not load in the daemon"
  CORE=1
  mcall() { "$LOGOSCTL" call lez_registry "$@" | j "d['result']"; }
  mcall setConfig "{\"sequencer_url\":\"http://127.0.0.1:$LEZ_RPC_PORT\",\"registry_id\":\"$REGP\"}" >/dev/null
  # ADR-26 open question: the module reads the same config folder as the CLI (both XDG_CONFIG_HOME of this run).
  assert_eq "module config_path = CLI config folder" "$XDG_CONFIG_HOME/lez-registry/config.toml" "$(mcall getConfig '{}' | j "d['config_path']")"
fi
# 1. claim with a wrong archive SHA-256: the archive is fetched, the hash differs, nothing is built.
upd "$ACID" "$ZERO"
V=$(vjson); echo "$V"
assert_eq "failing verdict and code" "SourceUnavailable archive-hash-differs" "$(echo "$V" | j "d['verdict']+' '+str(d['reason_code'])")"
assert_eq "verify --json recorded" True "$(echo "$V" | j "d['recorded']")"
S=$(sjson); echo "$S" | cut -c1-600
assert_eq "show --json verdict and local_result" "source-unavailable source-unavailable archive-hash-differs" \
  "$(echo "$S" | j "d['verdict']+' '+d['local_result']['verdict']+' '+d['local_result']['reason']")"
assert_eq "no current match mark" None "$(echo "$S" | j "d['local_mark']")"
assert_match "show prints the verdict and the reason" '^verdict +source-unavailable' "$("$CLI" show "$REGP")"
if [ -n "$CORE" ]; then
  R=$(mcall resolveProgram "{\"program\":\"$REGP\"}")
  assert_eq "module label.verdict, local_result, label.verified" "source-unavailable source-unavailable archive-hash-differs False" \
    "$(echo "$R" | j "d['label']['verdict']+' '+d['local_result']['verdict']+' '+d['local_result']['reason']+' '+str(d['label']['verified'])")"
fi
# 2. the claim is whole again: the failure lapses (a different claim), a real rebuild gives Match and replaces it.
upd "$ACID" "$ASHA"
assert_eq "lapsed failure shows unverified" unverified "$(sjson | j "d['verdict']")"
V=$(vjson); echo "$V" | cut -c1-400
assert_eq "verify verdict" "Match True" "$(echo "$V" | j "d['verdict']+' '+str(d['recorded'])")"
S=$(sjson)
assert_eq "show --json after the match" "match match" "$(echo "$S" | j "d['verdict']+' '+d['local_result']['verdict']")"
if [ -n "$CORE" ]; then
  R=$(mcall resolveProgram "{\"program\":\"$REGP\"}")
  assert_eq "module label.verdict, local_result, label.verified" "match match True" \
    "$(echo "$R" | j "d['label']['verdict']+' '+d['local_result']['verdict']+' '+str(d['label']['verified'])")"
fi
# 3. exceptions rule (docs/verify.md): same claim, source CID the node does not hold: concludes nothing, the match stays.
upd zDvZRwzkMissingMissingMissingMissingMissingMiss1 "$ASHA"
V=$(vjson); echo "$V" | cut -c1-300
assert_eq "same claim, no archive" "SourceUnavailable archive-not-found False" "$(echo "$V" | j "d['verdict']+' '+str(d['reason_code'])+' '+str(d['recorded'])")"
assert_eq "the match is kept" "match match" "$(sjson | j "d['verdict']+' '+d['local_result']['verdict']")"
if [ -n "$CORE" ]; then
  assert_eq "module still reads the match" match "$(mcall resolveProgram "{\"program\":\"$REGP\"}" | j "d['label']['verdict']")"
  "$LOGOSCTL" module unload lez_registry >/dev/null || true
  "$LOGOSCTL" package remove lez_registry -y >/dev/null 2>&1 || true
fi
upd "$ACID" "$ASHA"
if [ -z "$CORE" ]; then skip "no nix and no E2E_MODULE_LGX: the Core Module half of this step did not run"; fi

step "state decodes with stock SPEL" 1,25
# ADR-01: stock SPEL reads F's entry from its program account through the committed registry IDL.
if SPEL_OUT=$(scripts/spel.sh --idl idl/registry.json --program "$REGP" inspect "$P" 2>&1); then
  echo "$SPEL_OUT"
  assert_match "spel prints the entry name" "$FNAME" "$SPEL_OUT"
else
  echo "$SPEL_OUT" | tail -5
  if [ -x .lez/tools/bin/spel ]; then bad "stock SPEL inspect failed"; else skip "stock SPEL could not be built"; fi
fi

step "IDL unavailable keeps the metadata visible: missing CID, wrong hash, storage node down" 18 "When the IDL cannot be fetched (unknown CID, wrong hash, node down) the metadata still shows and the IDL status says why."
# A failed IDL fetch never fails a lookup (ADR-21): show exits 0, prints the entry, and names the IDL status. The CLI
# words it "idl  unresolvable (<reason>)" and "idl  hash-mismatch (...)". A second copy of F gives a program that is
# registered by nobody yet; AUTHOR (the genesis-funded deployer) pays, so no fee-reserve lesson applies.
FIX2=$(scripts/deploy-fixture.sh | grep '^PROGRAM_ID=' | tail -1); P2=${FIX2#PROGRAM_ID=}
[ -n "$P2" ] || bad "second fixture deploy printed no PROGRAM_ID"
ZERO=$(printf '0%.0s' $(seq 64))
N2=hello-noidl-$(date +%s)
# 1. an idl_cid that no node holds
OUT=$("$CLI" --json register --program "$P2" --author "$AUTHOR" --name "$N2" --version 0.1.0 --description "e2e: IDL cid not in storage" \
  --author-label e2e --tag noidl --idl-cid zDvZRwzkMissingMissingMissingMissingMissingMiss1 --idl-sha256 "$ZERO" \
  --source-url https://example.invalid/noidl --commit 0123abc)
assert_eq "register effect (missing CID)" applied "$(echo "$OUT" | j "d['effect']")"
S=$("$CLI" show "$P2"); echo "$S"
assert_match "metadata still printed" "^$N2 0\.1\.0 \(deployer\)" "$S"
assert_match "IDL reported unresolvable" '^idl +unresolvable \(' "$S"
assert_match "show --json status" unresolvable "$("$CLI" --json show "$P2" | j "d['idl']['status']")"
# 2. a CID the node does hold, under the wrong SHA-256
PUSHED=$("$CLI" --json idl push e2e/fixtures/hello/idl.json); HCID=$(echo "$PUSHED" | j "d['cid']")
OUT=$("$CLI" --json update --program "$P2" --author "$AUTHOR" --idl-cid "$HCID" --idl-sha256 "$ZERO")
assert_eq "update effect (wrong hash)" applied "$(echo "$OUT" | j "d['effect']")"
S=$("$CLI" show "$P2"); echo "$S"
assert_match "metadata still printed" "^$N2 0\.1\.0 \(deployer\)" "$S"
assert_match "hash mismatch reported" '^idl +hash-mismatch \(content does not match' "$S"
# 3. the storage node is down: the registry's own entry (IDL on storage) still shows, from a CLI cache that has no IDL
rm -rf "$XDG_CACHE_HOME/lez-registry/blobs"
scripts/storage-local.sh stop >/dev/null
assert_eq "storage node" stopped "$(scripts/storage-local.sh status)"
RC=0; S=$("$CLI" show "$REGP" 2>&1) || RC=$?
echo "$S"
assert_eq "show exit code with the node down" 0 "$RC"
assert_match "metadata still printed" '^lez-registry-e2e 0\.1\.0 \(deployer\)' "$S"
assert_match "IDL reported unresolvable" '^idl +unresolvable \(storage ' "$S"
# restart: the node keeps its data, so the IDL is served again
XDG_CACHE_HOME=$E2E/module-cache scripts/storage-local.sh start >/dev/null
assert_eq "storage node" running "$(scripts/storage-local.sh status)"
assert_eq "IDL served again after the restart" available "$("$CLI" --json show "$REGP" | j "d['idl']['status']")"

# The listing steps come last: the list-count assertions above stay valid, and the storage node is up again.
# AUTHOR (genesis-funded) pays every send here, so the fee-reserve lesson does not apply.
step "the registry lists itself with an icon: apply, listing get, Core Module getListing" 1,10,12,16,17 "The registry's own entry gets a 128 x 128 icon, a text and a link on Logos Storage. CLI and Core Module read it back, checked against the hash on chain."
LD=$E2E/listing; mkdir -p "$LD"
# A minimal PNG written with zlib only: a 128 x 128 diagonal gradient (and two bad ones for the refusals below).
python3 - "$LD" <<'PY'
import struct, sys, zlib
def chunk(t, d):
    c = struct.pack('>I', len(d)) + t + d
    return c + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
def png(path, w, h):
    raw = b''.join(b'\x00' + b''.join(bytes([(x * 2) & 255, (y * 2) & 255, ((x + y) * 3) & 255]) for x in range(w)) for y in range(h))
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
                           + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
d = sys.argv[1]
png(d + '/icon.png', 128, 128)
png(d + '/oversize.png', 300, 300)
open(d + '/truncated.png', 'wb').write(open(d + '/icon.png', 'rb').read()[:60])
PY
printf 'icon = "%s/%s.png"\ndescription_text = "The registry, listed in itself."\n[[link]]\nlabel = "Docs"\nurl = "https://example.org/docs"\n' "$LD" icon > "$LD/listing.toml"
"$CLI" listing check "$LD/listing.toml" | grep -q '^icon  *128 x 128 px' || bad "listing check should accept the 128 px icon"
# apply: the manifest repeats what register wrote, so the only change is the listing.
cat > "$LD/lez-registry.toml" <<TOML
program = "$REGP"
kind = "deployer"
name = "lez-registry-e2e"
version = "0.1.0"
author_label = "e2e"
description = "the registry's own entry"
tags = ["registry"]
idl = "$REPO/idl/registry.json"
source_url = "https://example.invalid/registry"
commit = "$(git rev-parse HEAD)"
source_archive = "$ACID"
source_sha256 = "$ASHA"
[build]
builder = "$BUILDER_TAG"
manifest_path = "${GUEST[1]}"
bin = "registry"
features = ""
[listing]
icon = "$LD/icon.png"
description_text = "The registry, listed in itself."
[[listing.link]]
label = "Docs"
url = "https://example.org/docs"
TOML
"$CLI" apply -f "$LD/lez-registry.toml" --author "$AUTHOR" --dry-run | tee "$LD/dry.txt"
assert_match "dry run plans only the listing" '^update: .*\(listing\)' "$(cat "$LD/dry.txt")"
OUT=$("$CLI" --json apply -f "$LD/lez-registry.toml" --author "$AUTHOR" | tail -1); echo "$OUT"
assert_eq "apply effect" applied "$(echo "$OUT" | j "d['effect']")"
assert_match "second apply" '^up to date' "$("$CLI" apply -f "$LD/lez-registry.toml" --author "$AUTHOR")"
S=$("$CLI" --json show "$REGP")
# the CLI shows the pointer as a "listing": {cid, sha256} object (null without a listing)
LCID=$(echo "$S" | j "d['listing']['cid']"); LSHA=$(echo "$S" | j "d['listing']['sha256']")
assert_eq "show --json carries listing_sha256 (64 hex)" 64 "${#LSHA}"
[ -n "$LCID" ] || bad "show --json has no listing.cid"
echo "listing cid $LCID sha256 $LSHA"
G=$("$CLI" --json listing get "$REGP"); echo "$G" | cut -c1-400
assert_eq "listing get --json" "available True ok 128" "$(echo "$G" | j "d['status']+' '+str(d['verified'])+' '+d['icon']['status']+' '+str(d['icon']['side'])")"
assert_eq "listing get description" "The registry, listed in itself." "$(echo "$G" | j "d['description']")"
# Refusals happen before any chain write: the revision must not move.
REV=$("$CLI" --json show "$REGP" | j "d['revision']")
for BAD in oversize truncated; do
  printf 'icon = "%s/%s.png"\n' "$LD" "$BAD" > "$LD/$BAD.toml"
  assert_fails "listing check refuses the $BAD icon" "$CLI" listing check "$LD/$BAD.toml"
  assert_match "problem named" '^problem: ' "$E2E_OUT"
  assert_fails "update refuses the $BAD icon" "$CLI" update --program "$REGP" --author "$AUTHOR" --listing "$LD/$BAD.toml"
done
assert_eq "revision unchanged after the refused icons" "$REV" "$("$CLI" --json show "$REGP" | j "d['revision']")"
# The Core Module: getListing answers from the pointer of a row; pixels are decoded and capped by `size`.
CORE=
if [ -n "${LGX:-}" ]; then
  "$LOGOSCTL" package install --file "$LGX" -y >/dev/null
  "$LOGOSCTL" module load lez_registry | grep -q '"status":"ok"' || bad "lez_registry did not load in the daemon"
  CORE=1
  mcall() { "$LOGOSCTL" call lez_registry "$@" | j "d['result']"; }
  mcall setConfig "{\"sequencer_url\":\"http://127.0.0.1:$LEZ_RPC_PORT\",\"registry_id\":\"$REGP\"}" >/dev/null
  row() { mcall listEntries '{}' | j "[e for e in d['entries'] if e['program']=='$REGP'][0]['$1']"; }
  assert_eq "row listing_cid" "$LCID" "$(row listing_cid)"
  assert_eq "icon_cached before any fetch" False "$(row icon_cached)"
  rm -rf "$E2E/module-cache/lez-registry/blobs"
  L=$(mcall getListing "{\"cid\":\"$LCID\",\"sha256\":\"$LSHA\"}"); echo "$L" | cut -c1-200
  assert_eq "getListing status, icon status, side" "available ok 128 128" \
    "$(echo "$L" | j "d['listing']['status']+' '+d['listing']['icon_status']+' '+str(d['listing']['icon']['w'])+' '+str(d['listing']['icon']['h'])")"
  # 128 x 128 x 4 bytes of RGBA, base64 with padding
  assert_eq "rgba base64 length" 87384 "$(echo "$L" | j "len(d['listing']['icon']['rgba'])")"
  assert_eq "getListing description and link" "The registry, listed in itself. example.org" \
    "$(echo "$L" | j "d['listing']['description']+' '+d['listing']['links'][0]['host']")"
  L=$(mcall getListing "{\"cid\":\"$LCID\",\"sha256\":\"$LSHA\",\"size\":64}")
  assert_eq "size 64 gives 64 x 64" "64 64 21848" "$(echo "$L" | j "str(d['listing']['icon']['w'])+' '+str(d['listing']['icon']['h'])+' '+str(len(d['listing']['icon']['rgba']))")"
  assert_eq "icon_cached true after the fetch" True "$(row icon_cached)"
  assert_eq "resolveProgram row carries the pointer" "$LCID" "$(mcall resolveProgram "{\"program\":\"$REGP\"}" | j "d['entry']['listing_cid']")"
  "$LOGOSCTL" module unload lez_registry >/dev/null || true
  "$LOGOSCTL" package remove lez_registry -y >/dev/null 2>&1 || true
fi
if [ -z "$CORE" ]; then skip "no nix and no E2E_MODULE_LGX: the Core Module half of this step did not run"; fi

step "a listing pointer that no node holds: the entry still lists and resolves" 18,12,16,11 "The author points F at a listing that is nowhere on storage: the listing reads as unavailable with a fixed sentence, and every other part of the entry is intact."
DEAD_CID=zDvZRwzkMissingMissingMissingMissingMissingMiss1; DEAD_SHA=$(printf 'ab%.0s' $(seq 32))
BEFORE=$("$CLI" --json show "$P" | j "d['name']+' '+d['version']+' '+d['author']+' '+d['idl']['status']")
OUT=$("$CLI" --json update --program "$P" --author "$AUTHOR" --listing-cid "$DEAD_CID" --listing-sha256 "$DEAD_SHA")
assert_eq "update effect (dead pointer)" applied "$(echo "$OUT" | j "d['effect']")"
S=$("$CLI" --json show "$P")
assert_eq "show --json: pointer set, metadata intact" "$DEAD_CID $BEFORE" "$(echo "$S" | j "d['listing']['cid']+' '+d['name']+' '+d['version']+' '+d['author']+' '+d['idl']['status']")"
RC=0; T=$("$CLI" show "$P" 2>&1) || RC=$?
assert_eq "show exit code" 0 "$RC"
assert_match "show prints the entry" "^$FNAME " "$T"
RC=0; G=$("$CLI" --json listing get "$P" 2>&1) || RC=$?; echo "$G"
assert_eq "listing get exits 1" 1 "$RC"
assert_match "listing get status is a failure word with a sentence" '"status":"(not-found|storage-unavailable)"' "$G"
assert_match "fixed sentence" '"reason":"The listing file (was not found on storage|is not available from storage now)\."' "$G"
assert_eq "list still has the entry" 1 "$("$CLI" --json list | j "sum(1 for e in d['entries'] if e['program']=='$P' and e['kind']=='deployer')")"
if [ -n "${LGX:-}" ]; then
  "$LOGOSCTL" package install --file "$LGX" -y >/dev/null
  "$LOGOSCTL" module load lez_registry | grep -q '"status":"ok"' || bad "lez_registry did not load in the daemon"
  CORE=1
  mcall() { "$LOGOSCTL" call lez_registry "$@" | j "d['result']"; }
  mcall setConfig "{\"sequencer_url\":\"http://127.0.0.1:$LEZ_RPC_PORT\",\"registry_id\":\"$REGP\"}" >/dev/null
  L=$(mcall getListing "{\"cid\":\"$DEAD_CID\",\"sha256\":\"$DEAD_SHA\"}"); echo "$L" | cut -c1-300
  assert_match "module getListing status" '^(not-found|storage-unavailable)$' "$(echo "$L" | j "d['listing']['status']")"
  assert_match "module getListing fixed sentence" '^The listing file (was not found on storage|is not available from storage now)\.$' "$(echo "$L" | j "d['listing']['reason']")"
  assert_eq "no icon pixels for a dead pointer" None "$(echo "$L" | j "d['listing']['icon']")"
  R=$(mcall resolveProgram "{\"program\":\"$P\"}")
  assert_eq "module resolveProgram still works" "$FNAME deployer $DEAD_CID" "$(echo "$R" | j "d['entry']['name']+' '+d['kind']+' '+d['entry']['listing_cid']")"
  assert_eq "module row icon_cached stays false" False "$(mcall listEntries '{}' | j "[e for e in d['entries'] if e['program']=='$P' and e['kind']=='deployer'][0]['icon_cached']")"
  "$LOGOSCTL" module unload lez_registry >/dev/null || true
  "$LOGOSCTL" package remove lez_registry -y >/dev/null 2>&1 || true
fi
# update --no-listing takes the pointer off again
"$CLI" update --program "$P" --author "$AUTHOR" --no-listing >/dev/null
assert_eq "pointer cleared" None "$("$CLI" --json show "$P" | j "d['listing']")"
if [ -z "${LGX:-}" ]; then skip "no nix and no E2E_MODULE_LGX: the Core Module half of this step did not run"; fi
