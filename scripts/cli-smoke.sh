#!/usr/bin/env bash
# End-to-end smoke for lez-registry on the local stack: register (dry run, then real), show, list, search,
# sync, update, show again, idl push/get/check, listing check/apply/get/--no-listing, pin, stats, plus an unregistered program. Uses the fixture from e2e/fixtures/hello.
# Starts what is not running (sequencer, storage node, registry, fixture) and stops what it started.
# Needs Docker (fixture build, skipped when built), logosctl with storage_module (scripts/storage-local.sh).
# Only the wallet in .lez/local and a throwaway config/cache under .lez/smoke are used.
set -euo pipefail
REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"
. pins.conf
. scripts/local-env.sh
export LEE_WALLET_HOME_DIR=$REPO/.lez/local/wallet LEE_WALLET_PASSWORD=
export XDG_CONFIG_HOME=$REPO/.lez/smoke/config XDG_CACHE_HOME=$REPO/.lez/smoke/cache
export LOGOSCTL
export LOGOSCTL_CONFIG_DIR=$REPO/.lez/storage/ctl
rm -rf "$REPO/.lez/smoke"; mkdir -p "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
W=$LEZ/target/release/wallet
wallet() { "$W" "$@" </dev/null; }
fail() { echo "FAIL: $*" >&2; exit 1; }
step() { echo; echo "== $*"; }

STARTED_SEQ= STARTED_STORE=
cleanup() {
  [ -z "$STARTED_STORE" ] || scripts/storage-local.sh stop || true
  [ -z "$STARTED_SEQ" ] || scripts/lez-local.sh stop || true
}
trap cleanup EXIT

step "stack"
# the wallet writes a testnet config when it finds none, which lez-local.sh start would then keep: ask only with a config
if [ -f "$LEE_WALLET_HOME_DIR/wallet_config.json" ] && wallet check-health >/dev/null 2>&1; then echo "sequencer already up"; else scripts/lez-local.sh start; STARTED_SEQ=1; fi
if scripts/storage-local.sh status | grep -qx running; then echo "storage already up"; else scripts/storage-local.sh start; STARTED_STORE=1; fi
REGP=$(scripts/deploy.sh local | grep '^PROGRAM_ID=' | tail -1); REGP=${REGP#PROGRAM_ID=}
[ -n "$REGP" ] || fail "registry deploy printed no PROGRAM_ID"
FIX=$(scripts/deploy-fixture.sh | grep '^PROGRAM_ID=' | tail -1); P=${FIX#PROGRAM_ID=}
[ -n "$P" ] || fail "fixture deploy printed no PROGRAM_ID"
echo "fixture program $P"

# The author signs and pays: a funded account of the local wallet.
AUTHOR=$(wallet account list 2>&1 | grep -o 'Public/[1-9A-HJ-NP-Za-km-z]*' | while read -r a; do
  wallet account get --account-id "$a" 2>&1 | grep -q 'Balance [1-9]' && { echo "${a#Public/}"; break; }; done)
[ -n "$AUTHOR" ] || fail "no funded account in the local wallet"

cargo build -q -p lez-registry
CLI=$REPO/target/debug/lez-registry
# A sequencer on another port (LEZ_RPC_PORT): the CLI's saved config names it. Written after the deploy, which saves registry_id.
[ "$LEZ_RPC_PORT" = 3040 ] || "$CLI" config set sequencer_url "http://127.0.0.1:$LEZ_RPC_PORT" >/dev/null
j() { python3 -c "import sys,json; d=json.load(sys.stdin); print($1)"; }
NAME=hello-smoke-$(date +%s)

step "register --dry-run (sends nothing)"
REG=(register --program "$P" --author "$AUTHOR" --name "$NAME" --version 0.1.0 --description "cli smoke fixture" --author-label smoke
     --tag smoke --idl idl/registry.json --source-url https://example.invalid/hello --commit 0123abc)
"$CLI" "${REG[@]}" --dry-run
"$CLI" show "$P" && fail "show found an entry before register" || echo "not registered yet (exit $?), as expected"

step "register"
OUT=$("$CLI" --json "${REG[@]}"); echo "$OUT"
[ "$(echo "$OUT" | j "d['effect']")" = applied ] || fail "register effect is not applied"

step "show"
"$CLI" show "$P"
S=$("$CLI" --json show "$P")
[ "$(echo "$S" | j "d['name']+' '+d['version']+' '+d['kind']+' '+d['freshness']")" = "$NAME 0.1.0 deployer fresh" ] || fail "show fields: $S"
[ "$(echo "$S" | j "d['idl']['status']")" = available ] || fail "idl not available: $S"
[ "$(echo "$S" | j "d['source']")" = live ] || fail "show source: $S"

step "list, search, sync"
"$CLI" list | tee "$XDG_CACHE_HOME/list.txt"; grep -q "$P" "$XDG_CACHE_HOME/list.txt" || fail "list misses $P"
"$CLI" search --name "$NAME" | tee "$XDG_CACHE_HOME/search.txt"; grep -q "$P" "$XDG_CACHE_HOME/search.txt" || fail "search --name misses $P"
[ "$("$CLI" --json search --name "$NAME" | j "d['count']")" = 1 ] || fail "search --name count"
[ "$("$CLI" --json search --tag smoke --author "$AUTHOR" | j "sum(1 for e in d['entries'] if e['program']=='$P')")" = 1 ] || fail "search --tag --author"
[ "$("$CLI" --json search --name no-such-program-xyz | j "d['count']")" = 0 ] || fail "search should find nothing"
"$CLI" sync --full
"$CLI" --json sync | j "d['entries']" | grep -qE '^[1-9]' || fail "sync entry count"

step "update version"
"$CLI" update --program "$P" --author "$AUTHOR" --version 0.2.0 --dry-run
OUT=$("$CLI" --json update --program "$P" --author "$AUTHOR" --version 0.2.0); echo "$OUT"
[ "$(echo "$OUT" | j "d['effect']")" = applied ] || fail "update effect is not applied"

step "show after update"
"$CLI" show "$P"
[ "$("$CLI" --json show "$P" | j "d['version']+' r'+str(d['revision'])")" = "0.2.0 r1" ] || fail "update not visible in show"
"$CLI" sync --full >/dev/null
"$CLI" search --name "$NAME" | grep "0.2.0" >/dev/null || fail "search shows the old version after sync --full"

step "idl push, get, check (registry's own entry)"
PUSH=$("$CLI" --json idl push idl/registry.json); echo "$PUSH"
CID=$(echo "$PUSH" | j "d['cid']"); SHA=$(echo "$PUSH" | j "d['sha256']")
[ -n "$CID" ] && [ ${#SHA} = 64 ] || fail "idl push output: $PUSH"
# A rerun finds the entry already on the chain (the registry id survives); the hash is deterministic.
if "$CLI" show "$REGP" >/dev/null 2>&1; then echo "registry entry already exists"; else
  OUT=$("$CLI" --json register --program "$REGP" --author "$AUTHOR" --name lez-registry-self --version 0.1.0 --description "the registry's own entry" \
        --author-label smoke --tag registry --idl-cid "$CID" --idl-sha256 "$SHA" --source-url https://example.invalid/registry --commit 0123abc); echo "$OUT"
  [ "$(echo "$OUT" | j "d['effect']")" = applied ] || fail "registry self register effect is not applied"
fi
"$CLI" idl check "$REGP" --file idl/registry.json | tee "$XDG_CACHE_HOME/check.txt"; grep -q '^match' "$XDG_CACHE_HOME/check.txt" || fail "idl check should match"
# Same IDL, different formatting: still a match (canonical hash).
python3 -c "import json; print(json.dumps(json.load(open('idl/registry.json')), indent=3, sort_keys=False))" > "$XDG_CACHE_HOME/reformatted.json"
[ "$("$CLI" --json idl check "$REGP" --file "$XDG_CACHE_HOME/reformatted.json" | j "d['result']")" = match ] || fail "reformatted IDL should match"
# A changed IDL: mismatch, exit 1.
python3 -c "import json; d=json.load(open('idl/registry.json')); d['tampered']=1; print(json.dumps(d))" > "$XDG_CACHE_HOME/tampered.json"
"$CLI" idl check "$REGP" --file "$XDG_CACHE_HOME/tampered.json" && fail "tampered IDL should not match" || echo "mismatch exits $?, as expected"
# get: the bytes come back through Logos Storage and are checked against the on-chain hash.
rm -rf "$XDG_CACHE_HOME/lez-registry/blobs"
"$CLI" idl get "$REGP" -o "$XDG_CACHE_HOME/got.json"
[ "$(python3 -c "import hashlib,sys; print(hashlib.sha256(open('$XDG_CACHE_HOME/got.json','rb').read()).hexdigest())")" = "$SHA" ] || fail "idl get bytes differ from the pushed hash"
"$CLI" idl check "$REGP" --file "$XDG_CACHE_HOME/got.json" | grep '^match' >/dev/null || fail "fetched IDL should match"
"$CLI" idl get "$P" >/dev/null || fail "idl get of the fixture entry"

step "pin, stats"
"$CLI" sync --full >/dev/null
PIN=$("$CLI" --json pin "$P"); echo "$PIN"
[ "$(echo "$PIN" | j "d['failed']")" = 0 ] && [ "$(echo "$PIN" | j "d['pinned']")" -ge 1 ] || fail "pin $P: $PIN"
"$CLI" pin "$REGP" | tee "$XDG_CACHE_HOME/pin.txt"; grep -q 'sha256 ok' "$XDG_CACHE_HOME/pin.txt" || fail "pin $REGP"
# Entries left by older runs may name content this node never held, so --all may exit 1; ours must be pinned.
ALL=$("$CLI" --json pin --all || true); echo "$ALL" | j "'\n'.join(('ok   ' if i['pinned'] else 'FAIL ')+i['program']+' '+i['what']+' '+i.get('reason','') for i in d['items'])"
# One row per CID: our fixture and the registry entry share the pushed IDL.
[ "$(echo "$ALL" | j "sum(1 for i in d['items'] if i['pinned'] and i['cid']=='$CID')")" = 1 ] || fail "pin --all did not pin our IDL: $ALL"
ST=$("$CLI" --json stats --by-month --verified); echo "$ST"
MONTH=$(date -u +%Y-%m)
[ "$(echo "$ST" | j "d['total']")" -ge 2 ] || fail "stats total: $ST"
[ "$(echo "$ST" | j "sum(d['by_month'].values())==d['total'] and d['by_month'].get('$MONTH',0)>=2")" = True ] || fail "stats by_month: $ST"
[ "$(echo "$ST" | j "d['deployer']+d['third_party']==d['total'] and d['authors']>=1 and d['image_ids']>=1")" = True ] || fail "stats split: $ST"
"$CLI" stats --by-month
echo "# team accounts" > "$XDG_CACHE_HOME/exclude.txt"; echo "$AUTHOR  # smoke author" >> "$XDG_CACHE_HOME/exclude.txt"
[ "$("$CLI" --json stats --exclude "$XDG_CACHE_HOME/exclude.txt" | j "d['total']")" = 0 ] || fail "stats --exclude should drop the only author"

step "verify: the registry rebuilds to Match, a one-line change gives Mismatch"
# Our own source, archived (git archive plus vendored guest dependencies) and pointed at by the registry's entry.
GUEST=(--manifest program/methods/guest/Cargo.toml --bin registry)
BUILDER=$(. pins.conf; echo "$BUILDER_TAG")
arch() { "$CLI" --json build --archive --src "$1" --commit HEAD "${GUEST[@]}"; }
A=$(arch "$REPO"); echo "$A"
OWNER=$("$CLI" --json show "$REGP" | j "d['author']")
"$CLI" update --program "$REGP" --author "$OWNER" --refresh-image --commit "$(git rev-parse HEAD)" --source-archive "$(echo "$A" | j "d['cid']")" \
  --source-sha256 "$(echo "$A" | j "d['sha256']")" --builder "$BUILDER" --manifest "${GUEST[1]}" --bin registry
"$CLI" show "$REGP" | grep '^local mark   none' >/dev/null || fail "a mark exists before the first verify"
V=$("$CLI" --json verify "$REGP" --elf); echo "$V"
[ "$(echo "$V" | j "d['verdict']")" = Match ] || fail "verify $REGP should be Match"
[ "$(echo "$V" | j "str(d['elf_equal'])+' '+str(d['mark_written'])+' '+(d['rebuilt_image_id']==d['live_image_id']==d['entry_image_id']).__str__()")" = "True True True" ] || fail "verify fields: $V"
"$CLI" verify "$REGP" --elf | tee "$XDG_CACHE_HOME/verify.txt" > /dev/null || fail "verify text run"
grep -q '^Match$' "$XDG_CACHE_HOME/verify.txt" && grep -q '^re-run  ' "$XDG_CACHE_HOME/verify.txt" && grep -q 'It does not mean the source is safe' "$XDG_CACHE_HOME/verify.txt" || fail "verify report text"
"$CLI" show "$REGP" | grep '^local mark   verified' >/dev/null || fail "show should list the local mark after a Match"
[ "$("$CLI" --json show "$REGP" | j "d['verdict']+' '+d['local_result']['verdict']+' '+str(d['local_mark'] is not None)")" = "match match True" ] || fail "show --json should carry verdict match"
"$CLI" show "$REGP" | grep '^verdict      match' >/dev/null || fail "show should print the verdict line"

# Offline switches (Req 19): a vendored archive needs no optional network, so no `network:` line is printed.
OFF=$("$CLI" verify "$REGP" --no-git --offline 2>&1 >/dev/null | grep -c '^network:' || true)
[ "$OFF" = 0 ] || fail "verify --no-git --offline printed $OFF network lines"
"$CLI" verify "$REGP" --no-git --offline > "$XDG_CACHE_HOME/offline.txt" || fail "verify --offline should still be Match"
grep -q '^Match$' "$XDG_CACHE_HOME/offline.txt" || fail "verify --offline should still be Match"
"$CLI" about > "$XDG_CACHE_HOME/about.txt"
[ "$(grep -c ' Off: ' "$XDG_CACHE_HOME/about.txt")" = 3 ] && grep -q '^No analytics are collected\.$' "$XDG_CACHE_HOME/about.txt" || fail "about should list three disclosures"

# A copy of the source with one string changed, registered as a third-party entry about the same program.
MOD=$REPO/.lez/smoke/modified-source
git clone -q --local "$REPO" "$MOD"
sed -i.bak 's/lpr:root:v1/lpr:root:v2/' "$MOD/program/registry_core/src/seeds.rs"
git -C "$MOD" -c user.name=smoke -c user.email=smoke@example.invalid commit -qam "smoke: one-line change"
B=$(arch "$MOD"); echo "$B"
TP=(--program "$REGP" --author "$AUTHOR" --commit "$(git -C "$MOD" rev-parse HEAD)" --source-archive "$(echo "$B" | j "d['cid']")" --source-sha256 "$(echo "$B" | j "d['sha256']")"
    --builder "$BUILDER" --manifest "${GUEST[1]}" --bin registry)
if "$CLI" --json register --third-party --name "$NAME-modified" --version 0.1.0 --description "smoke: modified source" --author-label smoke \
     --idl idl/registry.json "${TP[@]}" >/dev/null 2>&1; then echo "registered third-party entry"; else
  "$CLI" update --third-party "${TP[@]}" >/dev/null; echo "updated third-party entry"; fi
V=$("$CLI" --json verify "$REGP" --third-party "$AUTHOR" || true); echo "$V" # Mismatch exits 1
[ "$(echo "$V" | j "d['verdict']")" = Mismatch ] || fail "verify of the modified source should be Mismatch"
[ "$(echo "$V" | j "str(d['rebuilt_image_id']!=d['live_image_id'])+' '+str(d['mark_written'])")" = "True False" ] || fail "mismatch fields: $V"
[ "$(echo "$V" | j "str(d['recorded'])+' '+str(d['reason_code'])")" = "True image-id-differs" ] || fail "mismatch should be recorded with its reason code: $V"
"$CLI" verify "$REGP" --third-party "$AUTHOR" && fail "Mismatch should exit non-zero" || echo "Mismatch exits $?, as expected"

step "apply from lez-registry.toml (dry run, register, up to date, update)"
# A second fixture program would need another deploy, so apply manages a third-party entry for the same program.
mkdir -p "$XDG_CACHE_HOME/apply"
cat > "$XDG_CACHE_HOME/apply/lez-registry.toml" <<TOML
program = "$P"
kind = "third-party"
name = "$NAME-apply"
version = "0.1.0"
author_label = "smoke"
description = "apply smoke"
tags = ["smoke"]
idl = "$REPO/idl/registry.json"
source_url = "https://example.invalid/hello"
commit = "0123abc"
TOML
MF=$XDG_CACHE_HOME/apply/lez-registry.toml
"$CLI" apply -f "$MF" --author "$AUTHOR" --dry-run | tee "$XDG_CACHE_HOME/apply.txt"; grep -q '^register' "$XDG_CACHE_HOME/apply.txt" || fail "apply --dry-run should plan a register"
# CI mode: no wallet at all, still a plan.
NOW=$(env -u LEE_WALLET_HOME_DIR "$CLI" apply -f "$MF" --author "$AUTHOR" --dry-run); echo "$NOW"
echo "$NOW" | grep -q '^register' || fail "dry run without a wallet"
OUT=$("$CLI" --json apply -f "$MF" --author "$AUTHOR" | tail -1); echo "$OUT"
[ "$(echo "$OUT" | j "d['effect']")" = applied ] || fail "apply register effect is not applied"
"$CLI" apply -f "$MF" --author "$AUTHOR" | tee "$XDG_CACHE_HOME/apply.txt"; grep -q '^up to date' "$XDG_CACHE_HOME/apply.txt" || fail "second apply should be up to date"
sed -i.bak 's/^version = .*/version = "0.2.0"/' "$MF"
"$CLI" apply -f "$MF" --author "$AUTHOR" | tee "$XDG_CACHE_HOME/apply.txt"; grep -q '^update: .*(version)' "$XDG_CACHE_HOME/apply.txt" || fail "apply should patch only the version"
"$CLI" apply -f "$MF" --author "$AUTHOR" > "$XDG_CACHE_HOME/apply.txt"; grep -q '^up to date' "$XDG_CACHE_HOME/apply.txt" || fail "apply after update should be up to date"
step "listing: check, apply (set, up to date, clear, set again), get"
python3 - "$XDG_CACHE_HOME/apply/icon.png" <<'PY'
import struct, sys, zlib
def chunk(t, d):
    c = struct.pack('>I', len(d)) + t + d
    return c + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
w = 96
raw = b''.join(b'\x00' + bytes([40, 80, 160]) * w for _ in range(w))
open(sys.argv[1], 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, w, 8, 2, 0, 0, 0))
                              + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
PY
printf '\n[listing]\nicon = "icon.png"\ndescription_text = "listing smoke"\n[[listing.link]]\nlabel = "Docs"\nurl = "https://example.org/docs"\n' >> "$MF"
"$CLI" listing check "$MF" | grep '^ok: a reader will accept this listing' >/dev/null || fail "listing check should accept the smoke listing"
head -c 40 "$XDG_CACHE_HOME/apply/icon.png" > "$XDG_CACHE_HOME/apply/bad.png"
printf 'icon = "bad.png"\n' > "$XDG_CACHE_HOME/apply/bad.toml"
"$CLI" listing check "$XDG_CACHE_HOME/apply/bad.toml" && fail "a damaged icon should fail listing check" || echo "damaged icon refused (exit $?), as expected"
"$CLI" apply -f "$MF" --author "$AUTHOR" --dry-run | tee "$XDG_CACHE_HOME/apply.txt"; grep -q '^update: .*listing' "$XDG_CACHE_HOME/apply.txt" || fail "apply --dry-run should plan the listing"
OUT=$("$CLI" --json apply -f "$MF" --author "$AUTHOR" | tail -1); echo "$OUT"
[ "$(echo "$OUT" | j "d['effect']")" = applied ] || fail "apply listing effect is not applied"
"$CLI" apply -f "$MF" --author "$AUTHOR" | grep '^up to date' >/dev/null || fail "second apply with an unchanged listing should be up to date"
G=$("$CLI" --json listing get "$P" --author "$AUTHOR"); echo "$G"
[ "$(echo "$G" | j "d['status']+' '+str(d['verified'])+' '+d['icon']['status']+' '+d['description']")" = "available True ok listing smoke" ] || fail "listing get: $G"
mkdir -p "$XDG_CACHE_HOME/icon-out"
"$CLI" listing get "$P" --author "$AUTHOR" -o "$XDG_CACHE_HOME/icon-out" | grep '(matches the entry)' >/dev/null || fail "listing get text"
[ "$(ls "$XDG_CACHE_HOME/icon-out" | wc -l | tr -d ' ')" = 1 ] || fail "listing get -o should write one icon file"
"$CLI" update --third-party --program "$P" --author "$AUTHOR" --no-listing >/dev/null
"$CLI" listing get "$P" --author "$AUTHOR" && fail "a cleared listing should give exit 1" || echo "cleared listing exits $?, as expected"
"$CLI" apply -f "$MF" --author "$AUTHOR" | grep '^update: .*listing' >/dev/null || fail "apply should set the cleared listing again"
"$CLI" apply -f "$MF" --author "$AUTHOR" | grep '^up to date' >/dev/null || fail "apply after the listing is back should be up to date"

sed -i.bak 's/^name = .*/name = "renamed"/' "$MF"
"$CLI" apply -f "$MF" --author "$AUTHOR" --dry-run && fail "a changed name should be refused" || echo "name change refused (exit $?), as expected"
sed -i.bak -e 's/^kind = .*/kind = "deployer"/' -e "s/^name = .*/name = \"$NAME\"/" "$MF"
ERR=$("$CLI" apply -f "$MF" --author "11111111111111111111111111111112" --dry-run 2>&1) && fail "another author should be refused"
echo "$ERR" | grep -q 'third-party' && echo "other author refused with the hint" || fail "other author should get the third-party hint: $ERR"

echo; echo "PASS: cli-smoke"
