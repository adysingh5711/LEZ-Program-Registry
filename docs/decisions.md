# Decision log

Final decisions only. Rough notes live in docs/ideation/.

## G0: gate before the on-chain program (2026-11-14)

Evidence comes from our own spikes on a local standalone sequencer at LEZ
`v0.4.0-rc3`. ADR-01 to ADR-14 are the design records of the architecture.
This gate resolves ADR-01, keeps ADR-02 and ADR-05, and adds ADR-15 to ADR-24.

### ADR-01 Framework and IDL (resolved): actor guest on `lee_core`, IDL from stock SPEL

What the spike showed (SPEL branch `refactor/lez-v0.4.x`, commit `80a677c`):

- The 0.4 branch has no guest framework. Macros, `spel init` and the examples
  were retired. A program is written straight on `lee_core`.
- `spel generate-idl` works. It reads the core crate source and needs no chain.
- `spel inspect` (read) works against rc3.
- `spel deploy` fails: it counts loader segments over the whole binary
  ("splits into 3 segment(s) but 4 were supplied").
- `spel send` fails: SPEL pins a LEZ commit older than rc3 and calls
  `getProofsAndRoot` with parameters rc3 refuses (`-32602 Invalid params`).

Options:

| Option | Verdict |
|---|---|
| A. Raw guest and our own IDL generator | Rejected. Works, but the IDL is not "generated via SPEL", and we must then maintain a generator and a format that no other tool reads |
| B. Fork and patch SPEL (bump its LEZ commit, fix the segment count) | Rejected. A private fork of a draft branch must be redone at every LEZ tag. An evaluator cannot reproduce it with upstream SPEL. It still gives no guest framework |
| C. Hybrid: raw guest, stock SPEL for the IDL | **Chosen** |
| D. Wait for SPEL | Rejected. It blocks all work on a draft PR |

Decision:

- Guest: a thin `actor_entrypoint!` wrapper on `lee_core` at the pinned tag. All
  rules stay in `registry_core`. This is the shape SPEL's own 0.4 branch expects.
- IDL: `idl/registry.json` is the unmodified output of
  `spel generate-idl program/registry_core --message Msg --state State --events events --namespace lez_registry`
  at the pinned SPEL commit. CI regenerates it and fails on any difference.
- Interop check: the end-to-end test reads a registry entry with stock
  `spel inspect` and the committed IDL.
- Deploy: the LEZ wallet (`wallet program-loader deploy`).
- Writes: our SDK on the rc3 wallet library.

What we use SPEL for: `generate-idl` (build time) and `inspect` (test, and a
tool integrators can use). What we do not use: `spel deploy`, `spel send`, and
any SPEL crate inside the guest or the SDK (they pin a LEZ commit that conflicts
with rc3). We do not patch SPEL.

Shape choices that make the SPEL IDL complete:

- State is one Borsh enum `State { Account, ThirdParty, Root }`. The record tag
  is the Borsh variant index. One `--state` type then describes every record.
- Account ids are a local newtype named `AccountId`, so the generator types
  them as `account_id`.
- `Msg` holds the public messages only. Hop messages are a second enum
  `Internal` and are not part of the client interface.
- Field limits and seeds are written as doc comments. The generator copies
  them into the IDL. There is no IDL generator of our own.

Recheck at every phase boundary: when SPEL pins rc3 or later, `spel send`
becomes a documented second client. The guest does not change.

Upgrade path to a SPEL-only client: the hybrid keeps this open. SPEL 0.4 is
client side only, so the guest and the on-chain layout stay as they are. After
SPEL pins rc3 or later, four small changes follow. Bump the SPEL pin and
regenerate the IDL. Let `scripts/deploy.sh` call `spel deploy`. Add a
`spel.toml` that names the program address and the IDL. Turn on the
end-to-end step that registers through `spel send`. That step reports SKIP
until then. The SDK stays on the wallet library, because SPEL has no library
for quotes, read-back receipts, the index or `verify`. A future SPEL guest
framework changes one file, the wrapper. The new image needs a header update,
which is possible only before the freeze (ADR-13).

Recheck: stock SPEL (80a677c) cannot encode `Vec<String>` nested in a struct (`EntryFields.tags`), so `spel send` skips before it reaches the rc3 `-32602` error. When SPEL pins rc3 or later, re-test this encoding as well as the proof request.

### ADR-02, ADR-05, cost and loader check: proven by spikes

| Question | Result | Decision |
|---|---|---|
| Does a signature on `P` reach a later hop (A2)? | Yes. A third hop saw `is_authorized` for `P` through an unsigned middle actor. Without `P`'s signature it failed | ADR-02 stands |
| Can our program write a PDA or a foreign account's actor without that account signing (A3)? | Yes. The account must still be declared in the transaction | Third-party entries need the author's signature only |
| Does the chain enforce a timestamp window (A4)? | Yes. One hour early or late never executed. Time comes from the sequencer block | ADR-05 stands: window `[now_ms, now_ms + 600000)`, set by the first hop only. No clock read |
| Is a four-hop 2 KiB write affordable (R6)? | 119,379 cycles (1.2% of the per-transaction cap), 980,800 base units at the fee floor | Keep the per-author hop. No fallback needed |
| Can a program read loader state? | No. The loader has write messages only | No on-chain header check. The SDK reads actor `(P, LOADER)` |

Two findings shape later records. Authorisation is per account for the whole
transaction, not per route (ADR-16). A refused transaction still returns a
hash and fails silently (ADR-17).

### ADR-15 Logos Storage access: one trait, `logosctl` outside Basecamp, module call inside

Fact: `storage_module` v3.0.2 has no HTTP API and no CID gateway. It is a
plugin inside a `logoscore` daemon, driven with `logosctl call storage_module`.

| Option | Verdict |
|---|---|
| Run the user's `logosctl` as a subprocess | **Chosen** for the SDK, CLI, tests and CI |
| Call `storage_module` in process through the module host | **Chosen** for the Core Module inside Basecamp |
| Ship our own HTTP bridge next to the daemon | Rejected. It is a server on the client path that we must ship and secure |
| Link the storage library into the SDK | Rejected. It adds a second toolchain and a second node that drifts from the module Basecamp ships |
| Storage only inside Basecamp | Rejected. Registration runs in the CLI, and tests need a headless path |

Decision: `trait Blobs { put, get, pin }` in the SDK, with three implementations.

- `CtlBlobs`: runs `logosctl` (config `storage_ctl`, default `logosctl` on
  `PATH`). `storage_ctl_dir` sets the session directory. `put` uploads in
  chunks and takes the CID from the finalize call. `get` downloads to a
  temporary file under a size cap and a timeout. `pin` fetches the content
  into the user's node with advertising on.
- `ModuleBlobs`: the Core Module calls `storage_module` directly. The UI never
  talks to storage. It calls our Core Module.
- An in-memory store for unit tests.

Rules: chunk size 65,536 and advertise on are constants, so equal bytes give
an equal CID. The CID is stored as text and is only a locator. Integrity comes
from the SHA-256 on chain, checked before parsing. No `logosctl` gives
`NotConfigured`. A stopped node or a timeout gives `Unresolvable`. A read never
fails because of storage.

Limit, stated plainly: content is served only while a node that holds it is
up. We tested one node. Publishers keep a node running, and integrators pin
what they depend on.

### ADR-16 Public messages are accepted at the transaction root only

- Idea: refuse registry instructions that arrive as a nested call from another program.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: our spike showed that one signature authorises the account for
  every hop of the transaction. A program that the user calls for another
  reason can send `Update` to the user's author actor. `is_authorized` is true there.
- How: `Register` and `Update` require `from == None`. `Internal` messages
  require a sender inside the registry. The wrapper decodes `Msg` only at the
  root and `Internal` only from our own program.
- Cost: a program cannot register through composition. A program account that
  is a PDA of another program gets third-party entries only in v1.

### ADR-17 Writes: simulate, quote, send, then check by reading state

- Idea: show the fee before sending, offer a dry run, simulate first, and
  check a write by reading the chain back.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: on rc3 a transaction outside its window returned a hash and
  never executed. A hash proves nothing. The wallet library already simulates
  and measures the fee, so the quote costs no new code path.
- How: the SDK sends through the wallet path only. `--dry-run` prints cycles,
  gas limit, fee and reserve, and sends nothing. A simulated refusal is
  reported with its reason and costs no fee. After a send, the SDK reads the
  entry and returns `Applied`, `NotApplied` or `Unknown`. `NotApplied` is
  retried once with a fresh `now_ms`.
- Not taken: nonce reporting. A repeated `Register` fails with `SlotTaken` and
  a repeated `Update` writes the same fields, so a retry is safe by design.

### ADR-18 Project manifest and idempotent `apply`

- Idea: keep the entry's fields in a file in the program repository and let one
  command do only what is missing. Keep signing keys out of CI.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: adoption needs other authors to register and update without
  help. A reviewed file is easier than fifteen flags, and running it twice must be safe.
- How: `lez-registry.toml` maps one to one to the register arguments.
  `lez-registry apply` resolves the program, then registers, sends a patch of
  the changed fields, or reports "up to date". CI runs `build`, `idl push` and
  `apply --dry-run`. The signing run happens on the author's machine.
- Not taken: wrapping deployment (the LEZ wallet deploys) and guessing fields
  from the source tree.

### ADR-19 Local verification marks bind to the whole claim

- Idea: a local "verified" mark that lapses by itself after any change to what it relied on.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: a mark keyed by image id alone survives an update that
  points the entry at different source. The mark then vouches for a claim
  that nobody rebuilt.
- How: the mark stores `claim = sha256(image_id, source_commit, source_sha256, build config)`.
  It counts only while the live entry gives the same hash and the live loader
  header has the same image id.

### ADR-20 Look-alike defence with facts only

- Idea: flag entries for addresses that hold no program and list them last.
  Restrict the name character set.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: a deployer entry needs the key of account `P`, and the chain
  cannot check that `P` holds a program. Anyone can create a plain account and
  give it a deployer entry with a familiar name.
- How: `name` is printable ASCII, checked on chain. A sync reads the loader
  header of each new entry and stores "has a program" and the live image id.
  Lists and search show a "no program" flag and place those entries last.
  `resolve` always reads live state. The order uses facts only. It is not a score.

### ADR-21 Client cache discipline

- Idea: try a local cache before the network for IDLs, and drop a local index
  that no longer lines up with the chain.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: an IDL is addressed by its on-chain hash, so a cached copy
  is as good as a fresh one. Pre-release networks restart, and an index from
  before a restart is wrong without any sign of it.
- How: `fetch_idl` looks in a blob cache keyed by SHA-256, then asks the
  user's node. If Root's count is not above the highest cached sequence
  number, or the newest cached entry is gone, the index is dropped and rebuilt.
- Not taken: peer hints, mirror lists and hosted snapshots.

### ADR-22 `doctor` and a built-in registry image id

- Idea: one command that checks every dependency, and a warning for a change
  in the registry's own code.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: a run needs a sequencer, a wallet, `logosctl`, Docker and a
  correct clock. A wrong clock fails silently (ADR-05). The registry header
  stays mutable until the freeze (ADR-13), so users need to see a change.
- How: `lez-registry doctor` prints PASS, WARN or FAIL with a fix hint for:
  sequencer, clock against the latest block time, registry header, storage
  node, wallet home, Docker and builder image. The SDK carries the image id it
  was built with. A live registry header with another image id gives a
  warning. The command also shows the frozen state of the header.

### ADR-23 Self-grading demo keyed to requirement numbers

- Idea: a demo that marks each criterion PASS, FAIL or SKIP and exits non-zero on failure.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: the evaluator gets the map from transcript to prize
  checklist ready made.
- How: each step of the end-to-end script and of `demo.sh` names the LP-0023
  requirement numbers it proves, taken from our traceability table. The run
  ends with a summary table. CI keeps the transcript as evidence. A step whose
  optional tool is missing reports SKIP, never PASS.

### ADR-24 Integrator surface: a label inside the resolve reply

- Idea: give UI authors a ready one-line label, and keep method names clear of C++ keywords.
- Credit: idea seen in jefdiesel/lez-program-registry. No code or text was reused.
- Our rationale: five independent UIs must show the same facts in the same words.
- How: the `resolveProgram` reply carries `label { text, kind, freshness, verified }`.
  It is a field, not a second method. The module declaration step checks
  method names against the C++ keyword list.

### Prior-art ideas considered and not adopted

- Wallet lock file: a lost race shows as `NotApplied` and a retry is safe (ADR-17).
- Register and deploy in one transaction with a "born with the deploy" mark:
  the registry cannot read loader state, so the mark is an unchecked claim.
- Finer verdict and IDL status values: our five verdicts and five statuses cover the cases.
- Deterministic source archive recipe: the on-chain hash covers the uploaded bytes.
- Timer-driven pinner: `pin --all` from cron does the same.
- Hosted static snapshot of the registry: nothing is hosted in this design.
- Redirect and proxy rules for reads: storage no longer uses HTTP, and the
  sequencer client belongs to the wallet library.
- CI gate on cycle counts: the committed binary is already checked for reproducibility.
- Apps by publisher name: outside LP-0023. Parked for V2.

### Effect on work items

- P1-01: `State` enum and `AccountId` newtype. P1-03: ASCII name rule, first SPEL smoke run.
- P1-04, P1-06, P1-11: root-only rule (`NestedCall`). P1-07: window route only.
- P1-08: SPEL generator, no `program/idl-gen`. P1-09: raw wrapper, decode by sender.
- P2-01, P2-07, P2-08, P3-03, P3-10, P4-04: storage route of ADR-15.
- P2-04, P2-05, P2-06, P2-11, P3-02, P4-03, P5-01, P5-03, P5-05: ADR-17 to ADR-24.
- New: P3-11 `apply`, P3-12 `doctor`.

### Open for the user

- D-1 (the one question): which prize wording governs, the current text
  ("built with SPEL", "IDL generated via SPEL") or pending PR #188 ("LEZ actor
  program")? Recommended: keep ADR-01, which fits both. The program is an actor
  program, and the IDL is generated by SPEL. "Built with SPEL" is met as far as
  SPEL 0.4 allows, because that branch has no guest framework. We suggest
  asking the prize maintainers to accept this reading.
- D-2: continue, and optimise for time to the testnet release.
- D-3: build on the local standalone sequencer at the newest tag.
- D-4: keep the header mutable until submission, then freeze it. `doctor` makes a change visible.
- D-5: publish `docs/design.md`.
- D-6: accept a read-only Core Module in v1.
- D-7: build nothing for PR #188 until it merges.

## User decisions before phase 1 (2026-11-14)

- D-1: the hybrid of ADR-01 is accepted (raw actor guest, stock SPEL for `generate-idl` and `inspect` only). We will ask the LP-0023 maintainers to accept this reading.
- D-2 to D-7: plan defaults kept (continue to M6; local sequencer until testnet 0.4; header mutable until submission, then frozen; public `docs/design.md`; read-only Core Module in v1; nothing for PR #188 until it merges).

## Build route (2026-11-14)

### ADR-25 The guest is its own Cargo workspace with its own lockfile

What happened: `lez-registry build` gave image id `03f31632...238f`, while the
committed artifact held `61538f35...acea`. The guest source and
`registry_core` had not changed. The guest was a member of the root
workspace, so it built from the root `Cargo.lock`. Adding the SDK and CLI
crates moved the guest's `risc0-zkvm` from 3.1.0 to 3.0.5 and
`risc0-zkos-v1compat` from 2.2.3 to 2.2.2 in that shared file. A second
effect: `cargo risczero build` resolves on the host without `--locked`. The
guest and the host crates spelled the LEZ git URL in two ways, so each build
rewrote the root `Cargo.lock`.

| Option | Verdict |
|---|---|
| A. Keep the shared lockfile, regenerate the artifacts | Rejected. The image id moves again with the next host dependency. After the header freeze (ADR-13) that cannot be repaired |
| B. Guest in its own workspace, keep the old lockfile and the old id | Rejected. The old lockfile floated the guest to `risc0-zkvm` 3.1.0, above the pinned 3.0.5 that LEZ rc3 and the host prover use |
| C. Guest in its own workspace with a lockfile at the pinned versions, then regenerate the artifacts once | **Chosen** |

Decision:

- `program/methods/guest` is excluded from the root workspace and has its own
  `[workspace]` table and its own committed `Cargo.lock`.
- The image id now depends only on `program/methods/guest` (with its
  lockfile), `program/registry_core` and the builder image tag. A copy that
  holds only those two folders builds the same bytes. A change to the SDK,
  the CLI or the root `Cargo.lock` cannot move it.
- The guest lockfile was cut from the root lockfile, so the versions equal
  the LEZ rc3 set: `risc0-zkvm` 3.0.5 (`RISC0_VERSION`). `scripts/build-guest.sh`
  refuses to build when that version differs from `pins.env`.
- `rebuild` (the one build path, also used by `verify`) first runs
  `cargo metadata --locked` on the manifest. A missing or stale lockfile is an
  error. So the host resolve of `cargo risczero` has nothing to rewrite: a
  build cannot dirty the checkout and cannot use versions that are not committed.
- New image id: `dcf7ff2f5d6941ffd0a9fd78b663b2faf84fe057331752399d90b89da5267efa`.
  `artifacts/` and `docs/cycles.md` are regenerated. Only a local deploy
  existed, so the change cost one local redeploy.

Effect on work items:

- P3-04b: `cargo vendor` runs on the guest manifest, so the source archive
  holds the guest's dependencies only (236 packages, not the host set).
- P3-05 to P3-09: a verifier needs the source commit, the manifest path and
  the builder tag. Nothing outside the guest folder and `registry_core`
  enters the image.
- P5-07: the two-runner check compares against `artifacts/image_id.txt` as planned.
- Rule for publishers (P5-11 guide): give the guest its own lockfile and commit it.
