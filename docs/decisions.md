# Decision log

Final decisions only.

## G0: gate before the on-chain program (2026-11-14)

Evidence comes from our own spikes on a local standalone sequencer at LEZ
`v0.4.0-rc3`. All ADR-01 to ADR-32 are in this file. This gate resolves ADR-01,
keeps ADR-02 and ADR-05, and adds ADR-15 to ADR-24. ADR-14 and ADR-25 come
from later build work and sit at the end, and so do ADR-26 to ADR-32.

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

### Spike evidence for ADR-02 and ADR-05, cost and loader check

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

## Core design records (ADR-02 to ADR-13)

These records were made before the spikes. Each one lists the options we
rejected. Where a spike tested a claim, the result is in the evidence table
above.

### ADR-02 Deployer proof is the authorisation of the program account

- Context: a deployer entry must be signed by the account that deployed the
  program, and a client must tell it from a third-party entry without trusting
  a service.
- Options: record the fee payer of the deploy (the chain does not keep it),
  an off-chain attestation service (the prize rules out a central service),
  or trust an `author` field (anyone can write it).
- Decision: a deployer entry needs `is_authorized` on the program account `P`.
  The loader needed the same signature when it created `P`'s header.
- Consequence: this is the one deploy-time fact the chain keeps, and the
  registry reads it with no extra data. The spike confirmed that a signature
  on `P` reaches a later hop and that without it the write fails. The chain
  cannot tell whether `P` holds a program (see ADR-20).

### ADR-03 What lives on chain

- Context: the prize asks for pointers on chain and the content off chain, and
  asks us to weigh gas cost.
- Options: put the IDL in state (cost grows with every program), or store
  third-party verdicts on chain (it invites a trust list, ADR-08, and costs
  each verifier a transaction).
- Decision: the chain holds metadata, pointers, SHA-256 hashes, the build
  configuration and the list pointers. IDL bytes, source, verdicts and
  attestations stay off chain.
- Consequence: anyone can recompute a verdict, so none is stored. A 32-byte
  hash makes off-chain content tamper-evident. Field limits are in
  `registry_core::limits`. Measured cycles per operation are in
  [cycles.md](cycles.md).

### ADR-04 Enumeration by on-chain linked lists

- Context: clients must list and search entries with no indexer service.
- Options: node indexer events (nodes keep none by default), numbered index
  slots (every account a transaction touches is declared before it runs, so
  two people who register at once collide), a hosted indexer (the prize rules
  out a central service), or block scans (no cost bound).
- Decision: three singly linked lists. A global list with head and count in
  `Root`, a list per author, and a list per program for third-party entries.
  Each entry points to the previous one.
- Consequence: the lists need only accounts that are known in advance, so
  concurrent registrations do not break each other. A client walks the list
  one read per entry and keeps the result in a local index. The walk is
  sequential. Batching reads is the first upgrade.

### ADR-05 Timestamp by validity window

- Context: every entry records a time, and the registration timestamp must be
  trustworthy.
- Options: read the clock program (exact, but it adds a reply hop and a
  re-entrant handler), or send the time from the client and bound it.
- Decision: the client sends `now_ms`. The first hop sets the window
  `[now_ms, now_ms + 600000)`. The chain refuses the transaction outside it.
  The program never reads a clock (`WINDOW_MS` in `registry_core`).
- Consequence: one hop fewer and no state machine. The stored time is within
  ten minutes of block time, which is enough for monthly counts. A wrong local
  clock makes a write fail silently, so `doctor` checks the clock (ADR-22) and
  the SDK reads state after a send (ADR-17). The spike evidence is above.

### ADR-06 Source hosting

- Context: a rebuild needs the source, and a forge copy can disappear.
- Options: a repository URL only (the weakness the prize names), or a Logos
  Storage archive only (loses the readable link and the history).
- Decision: store both. The entry holds `source_url` and `source_commit` for
  people. It also holds `source_cid` and `source_sha256` for the archive.
- Consequence: the archive can include vendored dependencies, so a rebuild
  needs no network and still works after the forge copy is gone. The archive
  fields are optional. A patch can set the archive but not clear it.

### ADR-07 Verification strategy

- Context: an entry is a claim. It becomes a fact when someone rebuilds the
  source and gets the same bytes.
- Options: a verification service (central), an on-chain proof of the build
  (not feasible), or trust a published hash (says nothing about the source).
- Decision: `verify` rebuilds the source in a pinned RISC Zero container and
  compares the image id with the one in the program's loader header. The
  `--elf` option also compares the rebuilt bytes with the ELF read back from
  the loader.
- Consequence: any user can repeat it. A match means the bytecode came from
  this source and this builder. It does not mean the source is safe. See
  [verify.md](verify.md).

### ADR-08 Trusted-signer overlay

- Context: Solana's explorer ranks a hard-coded list of verifiers. That is a
  central trust root. The prize allows a user-configurable set.
- Options: a built-in list, or no mechanism at all (a user who trusts an
  auditor gets no help).
- Decision: no built-in list. A user adds account ids to `trusted_publishers`
  in their own config. The list is empty by default, `config` prints it, and
  no release ships it filled.
- Consequence: the UI and SDK can label entries by accounts the user chose.
  The trust decision stays with the user.

### ADR-09 Authorship transfer is left for a later version

- Context: the prize makes transfer optional.
- Options: build it now, or leave it out.
- Decision: leave it out. A transfer moves an entry between two per-author
  lists, and a singly linked list cannot do that cleanly (ADR-04).
- Consequence: `Msg` has no transfer message. The kept design for later is one
  transaction that both accounts authorise. `author` is not patchable.

### ADR-10 Name is fixed and not unique

- Context: a uniqueness rule needs someone to settle squatting disputes. That
  is curation, and the prize leaves curation out.
- Options: unique names with a first-come rule, or free names.
- Decision: two programs can share a name. A name cannot change after
  registration. It is printable ASCII, checked on chain.
- Consequence: `Patch` has no `name` field. Lists and search always show the
  program id and the entry kind next to the name.

### ADR-11 One SDK, thin clients

- Context: the CLI, the Core Module and five outside apps all read the same
  registry.
- Options: rules in each client, or one library.
- Decision: the rules live in `registry_core` and the SDK. The CLI and the
  Core Module call the SDK and hold no rules. Reads need no wallet.
- Consequence: all clients show one behaviour. Layouts and rules cannot drift
  between chain and client, because both use `registry_core`.

### ADR-12 The Core Module is read-only in v1

- Context: a write is a multi-signer transaction with declared actors. We did
  not test sending one from inside the module host.
- Options: add register and update to the module now, or ship reads first.
- Decision: the module has ten methods: lookup, search, IDL, local marks and
  config. (ADR-29 later adds an eleventh, `getListing`.) Register and update go through the SDK and the CLI. The UI shows the
  exact CLI command.
- Consequence: the prize asks for a module or SDK to register entries, and the
  SDK meets that. Someone who expects register inside the module will not find
  it in v1. This is listed as a known limit in [design.md](design.md).

### ADR-13 The registry header stays mutable until submission, then is frozen

- Context: the registry program is deployed once and users rely on its rules.
- Options: immutable from day one (a bug in the adoption window strands every
  entry at a dead program id), or mutable forever (the operator keeps the power
  to change rules under registered users).
- Decision: keep the loader header mutable until submission. Then send
  `UpdateHeader` with `immutable: true`.
- Consequence: layouts carry a version byte and messages are append-only, so a
  fix in place is possible until the freeze. `doctor` shows whether the header
  is frozen and warns when its image id differs from the one built into the
  SDK (ADR-22). The freeze has not happened yet.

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
  talks to storage. It calls our Core Module. It waits the way `CtlBlobs` does
  (poll `manifests` and the file size), never on a `...Done` event. A module
  method runs on the event-loop thread of the host. The host delivers events on
  that thread too, so no event arrives while a method waits. Measured:
  `storageDownloadDone` came 2 ms after a 10 s wait ended.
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
- Extended by ADR-26: the file keeps every verify result, not only a match.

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
  method names against the C++ keyword list. ADR-26 adds `verdict` to it.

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
  refuses to build when that version differs from `pins.conf`.
- `rebuild` (the one build path, also used by `verify`) first runs
  `cargo metadata --locked` on the manifest. A missing or stale lockfile is an
  error. So the host resolve of `cargo risczero` has nothing to rewrite: a
  build cannot dirty the checkout and cannot use versions that are not committed.
- New image id: `dcf7ff2f5d6941ffd0a9fd78b663b2faf84fe057331752399d90b89da5267efa`.
  `artifacts/` and `docs/cycles.md` are regenerated. Only a local deploy
  existed, so the change cost one local redeploy.
- Later change (2026-11-15): the id became `eab0e6e6...9dac` after the
  workspace `cargo fmt` pass moved panic line numbers in the guest. The id depends on
  formatting only through the guest and `registry_core` sources, so a pass over the
  SDK, CLI or UI crates cannot move it. `artifacts/` and `docs/cycles.md` follow.
- Later change (2026-11-15): the id became `2daa0870...4d02` after record layout 2
  added the listing pair to the entry (ADR-29). Two builds, in this checkout and in a fresh
  clone, gave the same ELF. Cycles rose 2.5% to 5.1% per hop. `artifacts/`, `idl/registry.json`
  and `docs/cycles.md` follow.

Effect on work items:

- P3-04b: `cargo vendor` runs on the guest manifest, so the source archive
  holds the guest's dependencies only (236 packages, not the host set).
- P3-05 to P3-09: a verifier needs the source commit, the manifest path and
  the builder tag. Nothing outside the guest folder and `registry_core`
  enters the image.
- P5-07: the two-runner check compares against `artifacts/image_id.txt` as planned.
- Rule for publishers (P5-11 guide): give the guest its own lockfile and commit it.

## Basecamp module route (2026-11-14)

### ADR-14 Core Module: a thin Rust crate behind the builder's `cdylib` interface, with a committed contract

Question (T9): how does `logos-module-builder` 0.3.3 turn `registry_ffi` into
a `type: "core"` module?

One fact changes the question. At 0.3.3, `interface: "cdylib"` does not wrap
any C ABI we bring. It means the module exports the Logos module C ABI
(`logos_module_dispatch`, `logos_module_get_methods` and others). For a Rust
crate the builder generates that ABI from a contract (`codegen.rust`). So the
builder cannot take `lpr_call` and `lpr_free` as they are. Every route needs
a small layer that names the methods (ten then, eleven since ADR-29). The choice is the language of that
layer and where the contract lives.

| Option | Verdict |
|---|---|
| A. `cdylib`, Rust first: the trait is in the crate and the contract is derived from it (`codegen.rust.trait`, the shape Pukaar uses) | Rejected. The method name on the wire is the Rust name, and the generator calls it in snake case. A trait method named `resolveProgram` does not compile. The module would expose `resolve_program`, a second spelling next to the ten names of `registry_ffi` |
| B. `cdylib`, contract first: a committed `lez_registry.lidl`, the builder generates the trait, our crate implements it (`codegen.lidl` plus `codegen.rust.crate`) | **Chosen** |
| C. `universal`: a C++ class that forwards to `lpr_call`, with the Rust library built by our own flake code (the shape of the faucet, `lez_core`, guestbook and counter) | Rejected for now. It adds a second language and a hand-written Rust build in the flake. Storage calls (P4-04) would be C++ with callbacks into the Rust `Blobs` trait. Kept as the fallback |
| D. Write the module C ABI by hand inside `registry_ffi` | Rejected. It repeats what the builder generates and must follow the protocol version by hand |

Evidence:

- Builder at tag 0.3.3 (`3a64943f`): `docs/configuration.md` (`interface`,
  `codegen`), `lib/mkLogosModule.nix` (Rust authoring), `templates/rust-module`
  and the doctest `cross-language-composition-reverse` (a contract-first Rust
  module).
- Our spike: a `lez_registry` skeleton with three methods. The call function
  sits in a second crate outside the module folder, as `registry_ffi` does.
  `nix build .#lgx` with builder 0.3.3 on aarch64-darwin passes (24 s with a
  warm store). The `.lgx` holds the plugin, the manifest and the `.lidl`.
- The plugin exports every `logos_module_*` symbol and passes Pukaar's load
  check (no unresolved symbol, `dlopen` works).
- A call through `logos_module_dispatch("resolveProgram", ["{\"program\":\"abc\"}"])`
  returns the JSON text from the Rust function. `resolve_program` returns
  `unknown_method`. So the wire names are the names in the `.lidl`.
- Option A with `resolveProgram` in the trait: the build fails (`E0599`, no
  method `resolve_program`).
- Not covered by the spike: the real `registry_ffi` with its LEZ dependency
  tree inside the Nix build, a load in `logoscore` or Basecamp, and Linux.
  P4-01 and P4-03 cover the first two. P4-08 covers Linux.

Decision:

- `modules/lez_registry/metadata.json`: `"type": "core"`, `"interface": "cdylib"`,
  `"codegen": { "lidl": "lez_registry.lidl", "rust": { "crate": "rust-lib" } }`.
- `lez_registry.lidl` is the public contract. It has the eleven methods (ten at
  first, `getListing` since ADR-29) with the
  same names as `registry_ffi::METHODS`. Each is `(args: tstr) -> tstr`. The
  argument is one JSON object as text. The reply is JSON text, or text that
  starts with `error: `.
- `rust-lib/` is a `staticlib` crate with its own `[workspace]` and its own
  `Cargo.lock`, cut from the root lockfile (same reason as ADR-25). It
  implements the generated trait `LezRegistryModule`. Each method is one line:
  `registry_ffi::call("<name>", &args)`. No rule lives in this crate.
- The module links `registry_ffi` as a Rust library. It does not pass through
  `lpr_call`. The C ABI (`lpr_call`, `lpr_free`, `registry_ffi.h`) stays the
  surface for callers outside Basecamp. Both paths run the same `call`
  function, so the replies are equal.
- We write no C++. The builder generates the Qt plugin glue.
- The flake keeps Pukaar's shape: `mkLogosModule`, a source step that copies
  `ffi/`, `sdk/` and `program/registry_core/` into the crate folder (the
  builder copies only that folder), and `rustEnv` plus
  `rustExtraNativeBuildInputs` for the native inputs of the LEZ crates.
- Fallback: if the LEZ tree cannot be built inside the builder's crate build
  after the escalation ladder, switch to option C. The `.lidl` and the method
  names stay, so the UI and integrators see no change.

How callers use it:

- The UI module has one funnel:
  `logos.callModuleAsync("lez_registry", method, [JSON.stringify(args)], done)`,
  with `logos.callModule` as the blocking fallback. `done` gets one string. A
  string that starts with `error: ` is shown as an error. Any other string is
  parsed as JSON.
- Another module declares `lez_registry` as a dependency and gets a typed
  client generated from our `.lidl` (flake output `lidl`, also inside the
  `.lgx`).
- From a shell: `logoscore call lez_registry resolveProgram '<json>'`.

Effect on work items:

- P4-01: builds option B from the spike skeleton with all the methods and the
  real `registry_ffi`. The expected work is the Nix build of the LEZ crates,
  not the glue. Rust 1.98.1 needs `nix.rust.toolchain` and a newer
  `rust-overlay` input: the overlay locked by builder 0.3.3 stops at 1.98.0.
  Pukaar's vendored `logos-rust-sdk-src` is not needed: the builder stages it.
- P4-03: the methods exist after P4-01. P4-03 adds the load test (install the
  `.lgx`, start `logoscore`, call a method, stop it), the `.lgx` check script
  with one `logos_module_dispatch` call, and the method table. The faucet's
  C++ test tree is not used. Method names must not be C++ or Rust keywords.
- P4-04: `ModuleBlobs` lives in the module crate, not in the SDK. The typed
  `modules().storage_module` client is generated into that crate only. It
  implements `registry_sdk::Blobs` and is passed to `registry_ffi::dispatch`.
  ADR-15 is unchanged in substance.
- P4-05 and P5-13: use the funnel above.

## Local verify results (2026-11-15)

### ADR-26 The mark file keeps the last verify result, not only a match

Context: the UI must tell six states apart: match, mismatch, stale, build
failed, source unavailable and not verified. `verified.json` held a record
only after a match of a deployer entry (ADR-19). So a mismatch found
yesterday looked the same as "nobody tried".

| Option | Verdict |
|---|---|
| A. Keep matches only | Rejected. A known mismatch shows as "not verified" |
| B. Rebuild on demand in the UI | Rejected. A rebuild takes minutes and needs Docker. The Core Module is read-only (ADR-12) |
| C. A second file for failed runs | Rejected. Two files need an order rule, and two writes are not atomic together |
| D. One record per entry in the same file, with the verdict in it | **Chosen** |

Decision:

- What is kept. `verify` writes one record per entry for `match`,
  `mismatch`, `build-failed` and `source-unavailable`. `Stale` is not
  written. It is a live fact: each lookup reads it from the chain.
- Key. The file stays `{registry: {key: record}}`. The key of a deployer
  entry is the program id, as before. The key of a third-party entry is
  `program:author`. A third-party result has its own slot, so a third-party
  match is now kept too.
- Old files. A record with no `verdict` field is a match, because the old
  writer wrote nothing else. There is no migration.
- Old clients. An older client knows only the `claim` field. A record that
  is not a match leaves `claim` empty and holds the hash in `subject`. So an
  older client reads "no mark" and never a match.
- A record counts by the rule of ADR-19: the live entry gives the same claim
  hash, and the live loader header has the image id of the entry. An edit of
  the name, the description, the tags or the IDL keeps the claim, so a match
  or a mismatch stays.
- A failed build and an unavailable source conclude nothing. They describe
  one attempt. They also lapse on any update of the entry (its `revision`),
  because the author can repair the source location that way.
- A record that does not count is ignored. It is not deleted.
- Which run wins. A new run replaces the record. There are two exceptions
  for the same claim. A run that concludes nothing does not replace a match
  or a mismatch. A match without `--elf` does not replace "the deployed
  bytes differ". Without these, an author who takes the source offline turns
  a recorded mismatch into a neutral state.
- Chain text in a record (`commit`, `builder`) is cut to 128 characters.
- State order: stale (live), then the record that counts, then not verified.
  One SDK function gives the state. No client computes it again.
- Replies. `resolveProgram` gains `label.verdict` (six names) and
  `local_result` (the details, or `null`). `localMark` gains `verdict` and
  `result`, and takes an optional `author` for a third-party entry.
  `label.verified` and the `mark` of `localMark` keep their meaning: set
  only for a current match. The methods and the `.lidl` do not change
  (ADR-12, ADR-14).
- Unknown values. A client that finds no `label.verdict` uses
  `label.verified`. A client that finds a name it does not know shows "not
  verified". Nothing defaults to a match.
- Reasons. A record stores a reason as a code from a closed list. The
  sentence for each code is fixed text in the SDK. No error message, path,
  URL or log text is stored or sent to the UI. The CLI prints the build log
  path at run time only.
- Trust rule. A local verdict is a fact about this machine. It is never
  written to the chain and never sent anywhere. The seal, `label.verified`
  and exit code 0 are for a match only.

Consequences:

- A user who found a mismatch sees it again in the UI and in `show`.
- `verified.json` now holds failed runs too. It holds public chain values, a
  hash, a code and the local time of the run.
- Known limit: `build-failed` has no reason code yet. The build step returns
  free text, and free text is not stored.
- Not changed: `setLocalMark` still writes a match on the word of the
  caller. The UI does not call it. One difference: it returns an error when
  an `elf-differs` mismatch for the same claim is on file, because a match
  without `--elf` must not replace it.
- Tested: unit tests in `sdk` (record format, old files, key, lapse and
  write rules, label, `verify`), `ffi` (all six states through
  `resolveProgram` and `localMark`) and `cli` (the `verify` and `show`
  lines). Not run: the six states on a live stack, and a read of a failure
  record by the Core Module inside Basecamp.

## UI rules and list rows (2026-11-15)

### ADR-27 Two more pattern places, and a lozenge for the selected row

Context: the design rule allowed patterns in three places only: the header,
empty states and the verified seal. So the work area, where a person spends
the time, had no royal detail at all. The selected list row had a 2 px gold
bar on its edge and the same fill as a hovered row. A parked mouse then made
two rows look selected.

Decision (the user approved all three points):

- A lozenge ornament in section rules. It is a 1 px hairline with one 8 px
  lozenge at its centre, above a major section title. It is line art.
- A lattice band in the trust plate. The lozenge lattice sits only in the
  band behind the state mark, at the opacity of an empty state. The verdict
  and its sentence sit beside the band, on the plain panel.
- The selected row gets a gold lozenge mark at its start and a fill of its
  own. The 2 px bar goes away. Hover gets a weaker fill.
- The pattern rule now names five places: header, empty states, verified
  seal, trust-plate band and section-rule ornament. Two limits stay: never
  behind text, and never in dense rows (lists, definition rows, forms, the
  IDL viewer, settings, buttons). The header title, and the title and one
  line of an empty state, are the only text on a pattern, as before.

Also corrected, a fact and not a choice: the panel width. The design note
said "windows 800 to 1400 px". We read the Basecamp 0.3.2 source. A module
fills the workspace and cannot size itself. The panel is the window width
minus 96 px: about 704 px at the 800 px minimum window, about 1504 px at
the 1600 px launch size, and wider on a larger window, with no upper limit.
It is narrower only in a hidden developer grid. The target is about 700 to
1500 px and wider, with a maximum content width. A narrower panel must not
break, and it is not a layout target.

Consequences:

- `modules/lez_registry_ui/DESIGN.md` carries the new pattern rule, the
  selection rule and the panel width.
- The seal keeps its one meaning (ADR-26). The band is behind every state
  mark, so it says nothing about the state. The state is in the mark, the
  word and the colour.
- Not tested: the width on Linux and Windows at run time, and a later
  Basecamp layout. One screenshot on macOS agrees with the formula.

Amended by ADR-30: the band is drawn at 22%, with a token of its own, and
the pattern rule names a sixth place, the program mark.

### ADR-28 List rows carry the local verdict, and the core checks it live

Context: the list needs a trust mark in each row and a "Verified here"
filter. So the UI needs the verdict of every row (ADR-26), not only of the
open entry.

A fact that decides this: the local index reads a row one time, when the
entry is new. It keeps the entry and the loader header image id from that
read. A later update of the entry, or a later upgrade of the program, does
not reach the row before a full sync. So a row does not know the live image
id, and it does not know the live claim. A verdict computed from the row
alone can say "match" for a claim that the chain no longer holds, with no
limit on how old that is.

| Option | Verdict |
|---|---|
| A. One `localMark` call per row | Rejected. N module calls. Each one does a full resolve: the entry, the header and the IDL from storage. A third-party row has no cache fallback. The filter is wrong until the last reply arrives |
| B. The list reply carries a verdict computed from the index alone | Rejected. No chain call, but a row can show a match that nobody checked against the live claim |
| C. The list reply carries the verdict, and the core reads again only the rows that have a record on file | **Chosen** |

Decision:

- Reply. Each row of `listEntries` and `searchEntries` gains one field,
  `verdict`, with the six names of ADR-26. Nothing else changes. The
  methods and the `.lidl` stay as they are (ADR-12, ADR-14).
- One file read. A list call reads `verified.json` one time, not once for
  each row.
- Live check. For each returned row with a record on file under its key
  (the program id, or `program:author`), the core reads the entry and the
  loader header from the chain again: two reads for each such row. It
  replaces the row in the index, so the name and the version in the row are
  current too. Then the one SDK function of ADR-26 gives the state. So
  `match`, `mismatch`, `build-failed`, `source-unavailable` and `stale` in a
  row are checked against the live claim hash and the live image id.
- Rows with no record. The core reads nothing for them. Their verdict is
  `unverified`. A row never says `stale` from the index alone: that value
  is as old as the row and is wrong in both directions. So `unverified` in
  a row can be `stale` in `resolveProgram`. Both say the same about this
  machine: no match here.
- Cost. One module call, one file read, and two chain reads for each
  returned row with a record. A user has a record for the few programs
  verified on this machine, not for the whole list. A search that returns
  none of them adds no chain read.
- Cache answer. With the sequencer down, `source` is the cache object and
  no check is possible. The row verdicts are then as of the local index.
  The rule of ADR-26 holds: show the age. The UI draws such a row mark
  without its state colour.
- Filter. "Verified here" keeps the rows with `verdict` equal to `match`.
  It runs in the UI with no call. For a cache answer the chip and the
  verified shelf say "Matched on file", never "verified".
- Open product choice: the chip tests each entry's own verdict. The shelf of
  ADR-30 tests the entry on the face of the card. We have not chosen one rule.
- Older core. A row with no `verdict` field comes from an older core. The
  UI then draws no trust mark in the row and does not offer the filter. It
  does not fall back to one call per row. A name the UI does not know shows
  as "not verified". Nothing defaults to a match.
- Broken mark file. When `verified.json` cannot be read, the rows carry no
  `verdict` and the list still loads. The UI treats it like an older core.
  `resolveProgram` reports the error when an entry opens, as before.
- The open entry wins. `resolveProgram` is always the newer read. When the
  detail pane has a live verdict for an entry, the row of that entry shows
  the same verdict.

Consequences:

- A row can never show a match for a claim or an image that the chain no
  longer holds, as long as the list answer is live.
- A list call now makes chain reads that grow with the number of local
  records in the result. Known ceiling: the reads run one after another.
  With hundreds of records, batch them or check only the visible rows.
- Known limit, older than this decision: a row with no record still shows
  the entry as it was first read. An updated name or version shows in the
  list only after a full sync (`listEntries` with `full: true`).
- Known limit: `cache_age_secs` is the age of the last sync, not of each
  row. A row with a record is as fresh as the last live list call that
  returned it.
- The CLI output does not change.

## Store model and listing manifest (2026-11-15)

Status of both records: decided, not built yet. ADR-29 changes the entry
format, so it is built before the header freeze (ADR-13). The freeze waits
for it.

### ADR-29 A listing pointer on the entry, a manifest on Logos Storage

Context: an entry has no picture. When the author supplies a logo, that
logo is the right icon for the program. Screenshots, a longer description
and links are the next requests of the same kind. The user decided: yes,
through one optional pointer to a hash-checked manifest on Logos Storage. The registry is
permissionless, so an icon can copy the logo of another project.

| Option | Verdict |
|---|---|
| A. Two fields on the entry, `listing_cid` and `listing_sha256`, like the IDL pair | **Chosen** |
| B. A separate listing record at its own PDA, written by a new message | Rejected. A list needs the pointer of every row, so a sync reads two accounts for each entry. It also adds a message, a hop and a seed. Its one gain is that old entries keep their layout, and no public entry exists yet |
| C. One optional struct field | Rejected. Clearing it through a patch needs an option inside an option, a type that stock SPEL has not been shown to describe. Option A uses only types the IDL already has |
| D. The icon inside the source archive or the IDL | Rejected. An archive can be megabytes, and a grid of icons fetches one for each card. The IDL is SPEL output that we do not edit |
| E. An icon CID inside a tag | Rejected. A tag is 24 bytes, and a tag is not a pointer |
| F. An image URL (a forge avatar, a website) | Rejected. It puts a web service on the read path, and it has no hash |

Decision, on chain:

- `Entry` and `EntryFields` gain `listing_cid` (text, up to 128 bytes) and
  `listing_sha256` (32 bytes). An empty `listing_cid` means "no listing".
  The hash is then ignored. This is how the IDL pair says "no IDL".
- `Patch` gains both as optional fields. `None` leaves a field alone. An
  empty `listing_cid` clears the listing, so an author can take an icon back.
- The chain checks the length only. It cannot read storage (ADR-03).
- The listing is not part of the claim hash (ADR-19). A new icon keeps a
  local match or mismatch. It bumps `revision` like any update.
- This breaks the record format. The layout byte becomes 2. No public
  deployment exists, so there is no migration: a local chain is reset. The
  image id, the artifacts, the IDL, the test vectors, the cycle table and
  the id built into the SDK are regenerated once.
- Size: 36 bytes more for an entry with no listing, 164 bytes more at the
  limit. The largest entry grows from 2,176 to 2,340 bytes. The build item
  measures the cycle table again.
- SPEL check: stock SPEL at the pinned commit generated the IDL for a copy
  of `registry_core` with these fields. The types are `string`, a 32-byte
  array and their options. All four are already in `idl/registry.json`.

Decision, the manifest:

- One canonical JSON file of at most 16 KiB. `listing_sha256` is the
  SHA-256 of those bytes. Keys: `v` (1), and optional `icon`, `description`,
  `links` and `screenshots`.
- `icon` is `{cid, sha256, type}`. The only type is `image/png`. The file is
  at most 64 KiB, square, 64 to 256 px a side.
- `description` is plain text of at most 4,096 bytes. `links` holds at most
  six `{label, url}` pairs, each URL `https://` and at most 200 bytes.
  `screenshots` holds at most four PNG references of at most 512 KiB each.
- A client ignores a key it does not know. A higher `v` is not shown.
- No category in the manifest. Tags on chain stay the only source, because
  a shelf must be computed from the local index with no fetch.
- The hashes chain: the entry names the manifest hash, and the manifest
  names each blob hash. Every blob is checked before it is parsed or decoded.

Decision, untrusted content:

- PNG only. No SVG, no animation, no second image decoder.
- The core decodes the icon in Rust under size limits and writes a new PNG
  into its cache. The UI never loads an image file or URL (see the spike
  line below). Bytes from the network never reach QML.
- Text is drawn as plain text. A link is shown with its full URL. It opens
  only on a click, and the client never fetches it.
- Fetch rules are the ones of the IDL (ADR-21): the cache keyed by SHA-256
  first, then the user's node. Caps: 16 KiB and 5 s for the manifest, 64 KiB
  and 5 s for the icon.
- A missing, oversized, corrupt or mismatching file never fails a lookup or
  a list. The entry shows the generated program mark (ADR-30), and the
  detail page says why in one fixed sentence chosen by a reason code.

Icon check as built (`icon_png` and `store_icon` in `sdk/src/listing.rs`):

- Crate: `png` 0.18.1, pinned with `=`. Pure Rust, MIT OR Apache-2.0. It
  pulls `fdeflate` 0.3.7 and `miniz_oxide` 0.8.9 (second copy, beside 0.9.1).
  `deny.toml` is unchanged: all three licences are already allowed. The
  Core Module lockfile gained the same three entries. The hand check with
  `crc32fast` and `flate2` was not needed.
- Order: size cap (64 KiB), then the PNG signature and the IHDR bytes read by
  hand. A side that is not square or is outside 64 to 256 px is refused
  before the decoder exists, so a small file that declares a huge image
  allocates nothing. The declared MIME is never an input: the signature
  decides, so JPEG, GIF, WebP and SVG fail here.
- Decode: `Limits` of 1 MiB, transformations `EXPAND | STRIP_16`, first
  frame only, then `finish()` reads to IEND, so a bad CRC anywhere, a
  truncated file or a missing IEND is refused. Interlaced files are accepted
  (the decoder is memory safe and the output is not interlaced). An animated
  PNG gives its first frame and loses `acTL`, `fcTL` and `fdAT`.
- Encode: a new PNG, 8 bits, the colour type the decoder gave (grayscale,
  gray with alpha, RGB, RGBA; a palette becomes RGB or RGBA). Only IHDR,
  IDAT and IEND are written, so text, EXIF, profiles, gamma and private
  chunks are dropped. The same input gives the same bytes, and the output
  is a fixed point of the check. The output is capped at 320 KiB (the raw
  size of the largest accepted image, plus a margin).
- Inflate bombs: the decoder stops inflating when the pixels the header needs
  are complete and ignores the rest of the stream, so the work is bounded by
  the 256 x 256 limit, not by what the stream could expand to. Such a file
  is not refused. It gives a normal small image.
- Output: written next to the listing cache with write-then-rename. Every
  failure is one `Failure` kind with its fixed sentence (`Invalid`, and
  `TooLarge` for an input over the cap), and no decoder text is kept.

Decision, clients:

- The Core Module gains an eleventh read-only method, `getListing`. Its
  arguments are the pointer, `{cid, sha256}`. It needs no chain read. This
  amends the count in ADR-12 and ADR-14. The other ten methods keep their
  names and arguments.
- Every entry in a reply (rows, `resolveProgram`, `entriesByAuthor`,
  `thirdPartyEntries`) gains `listing_cid` and `listing_sha256` (empty
  strings with no listing) and `icon_cached`, a stat of the cache. A list
  call never fetches a listing and never carries pixels: one icon is up to
  88 KB of base64, so `getListing` returns it, one call for one icon.
- The UI asks for one listing at a time, for visible cards only.
- CLI: `--listing <file>` on `register` and `update`, a `[listing]` table
  for `apply`, and `listing check`, `listing push` and `listing get`. The
  flag is not `--manifest`: that name is taken by the guest manifest path.
  `pin` keeps the listing blobs too.

The UI rules for an author icon:

- It never stands alone. The name, the kind word, the author label and the
  short program id sit beside it.
- Only the deployer entry gives a program its face. A third-party icon
  shows only inside that claim's own row or page, never on the program card.
- It never changes a trust state. It has the same frame in all six
  verdicts, and no seal or colour is drawn on it.
- The program mark stays beside the program id as a small identity mark. An
  author cannot choose it, so two programs with one logo still differ.

Consequences and limits:

- One chain change now covers later additions: a new manifest key needs no
  new program.
- The hash proves which bytes the author named. It does not prove whose
  logo it is. The rules above are the answer, not a check.
- Qt never decodes an author PNG: the UI draws pixels that our own decoder
  produced.
- Content is served only while a node holds it (ADR-15).
- One new dependency: a Rust PNG crate, in the SDK and the Core Module.
- Screenshots are in the format. The first build does not draw them.
- Spike on Basecamp 0.3.2: the host sandbox blocks `file:`, `data:` and
  `image:` sources for a UI module, so `getListing` returns the core's decoded
  pixels (`icon: {w, h, rgba}`, base64, at most 128 px, box-filter scaling) and
  the UI draws them on a Canvas. The PNG re-encode only feeds the cache file.

### ADR-30 Store model: cards by program, shelves by rule, a program mark

Context: the front page opened on a search box and a table. A person had to
know a name before finding anything, and every entry looked the same. The
user asked for a store-like page, and decided the three points marked below.

| Option | Verdict |
|---|---|
| Shelves on the home page, each named by its rule | **Chosen** |
| A filter rail and a grid as the home page | Rejected as home. It takes width at 704 px and opens on a console. The rail is used inside results from 1000 px |
| A hero panel or a carousel | Rejected. Both imply an editor who chose, and a carousel hides content from the keyboard |
| A closed category set on chain | Rejected. It is curation, and it needs program rules |
| Free tags alone | Rejected. Spelling variants and one-off tags make empty shelves |
| Popularity, ratings, install counts, "featured" | Rejected. The registry holds none of these, and LP-0023 leaves curation out |
| A name initial, or a hue per program, as the fallback icon | Rejected. Names are not unique (ADR-10), and colour carries status here |

Decision:

- Two views of the same rows (user decision). Cards group the entries by
  program: one card for each program. Table keeps one row for each entry,
  as today. The filters are shared.
- The face of a card is the deployer entry. A program with no deployer
  entry shows its newest third-party entry, with the words "Claim by" and
  the author. A card says how many other descriptions exist. The tags of
  the face entry place the card in a category.
- A shelf is a rule that anyone can recompute from chain data or from this
  machine: recently registered, verified on this machine, with an
  interface, source archived on Logos Storage, and by tag. The rule is
  printed under the title. Sort orders are named the same way.
- Words the UI never uses for a shelf, a sort or a badge: featured,
  popular, top, trending, official, trusted, recommended, rating.
- Categories are tags plus a small map shipped in the UI module. Known
  tags: `token`, `defi`, `governance`, `identity`, `wallet`,
  `infrastructure`, `example`. "Other" is every program with none of them.
  The map folds spelling variants. It is listed in the About screen. It is
  not on chain, and a tile says "tagged by their authors".
- The signals are facts only: the local verdict, the entry kind, the
  dates, the revision count, the number of other descriptions, IDL set,
  source archived, and "no program on chain". The module replies do not
  change for grouping. It runs in the UI.
- Search notes (later fix). A card found by a search of another description
  says "Found in another description", not a verdict word. A card whose
  program the last full list did not hold says "deployer entry not read",
  because "no deployer entry" would claim a read that did not happen.
- Third-party view (later fix). The 40 px icon says "Icon supplied by this
  third party, not by the deployer.", and the listing text is headed as this
  third party's listing.
- Icon (user decision). A deployer entry with a valid author icon
  (ADR-29) shows that icon. Every other card shows the program
  mark: a small symmetric figure of lozenges drawn from the 32 bytes of
  the program id, in gold only. It is the same on every machine.

Amendment of ADR-27 (the user approved both points):

- The lattice band in the trust plate is drawn at 22%, up from 12%. It gets
  a token of its own, because an empty state keeps 12% under its text. The
  band is the same for all six verdicts, so it still says nothing about the
  state. Worst mark contrast on the band at 22% is 4.4:1 (3:1 is needed).
- The pattern rule names a sixth place: the program mark. It is allowed as
  the fallback icon of a card or a detail page, and as a small identity
  mark beside a program id. Both limits stay. It is never behind text and
  never in a dense row, so Table rows draw no mark and no icon.

Consequences:

- A person can browse before knowing a name. A developer keeps the table.
- The same program can sit on several shelves. A shelf is a view, not a
  rank.
- A program with no known tag is found under "Other" and by search.
- Not built yet. The UI design note carries the band and the sixth place.

## Upgrade (2026-12-11)

### ADR-31 LEZ v0.4.1 upgrade

What happened: LEZ `v0.4.1` was released on 2026-11-30. SPEL `v0.8.1` pins it.
We moved from `v0.4.0-rc3`, risc0 3.0.5 and SPEL `80a677c`. The public
surface is kept: the eleven Core Module methods, the CLI commands, flags and
JSON, the SDK API and the program's instruction set.

| Pin | Before | After |
|---|---|---|
| LEZ | `v0.4.0-rc3` | `v0.4.1` (`34782113`) |
| risc0-zkvm | 3.0.5 | 3.1.0 |
| risc0-binfmt, zkos-v1compat (SDK) | 3.0.2, =2.2.2 | 3.0.6, =2.2.3 |
| SPEL | `refactor/lez-v0.4.x` at `80a677c` | `v0.8.1` (`2258072`) |
| Rust toolchain, builder image | 1.98.1, `r0.1.91.1` | unchanged |

Decision: bump the pins and fix only what the compiler and the tests showed.

- Authority is now declared per actor, and passes only as explicit grants.
  In rc3 a program's hop inherited the signatures of the transaction root. In
  v0.4.1 `ReceiveInput.is_authorized` is a method over `grants`, and a sync
  message carries only the grants its sender attaches. The registry's chain
  (author actor, Root, slot `(P, REG)`) needs the grant over `P` at the last
  hop for a deployer entry. The guest wrapper now attaches every grant the hop
  holds to the message it forwards (`SyncMessage::with_grants`). The rules in
  `registry_core` did not change: the same hops, the same `Unauthorized` check.
  The test runner declares the signers as `Authority::Signer`.
- The wallet no longer exposes `get_account_public_signing_key`. `keys_available`
  asks `get_account_initial_key`. The SDK and the CLI keep their signatures.
- Signatures now bind to the zone, and `sequencer_service setup` salts the
  genesis, so a local chain made by rc3 cannot be reused. `scripts/lez-local.sh`
  needs no change. The public dev funder secret in `scripts/deploy.sh` and
  `scripts/deploy-fixture.sh` is now `10a26a9a...`, imported with
  `wallet account import public --secret`. It is the first funded account of
  the local network config.
- New image id `3d08f8512a18d3cbc46d4ae646186399a8414702505ec59a2f2cb5a909efb9c0`
  (the guest lockfile moved to risc0-zkvm 3.1.0, `lee_core` v0.4.1 and the
  wrapper change). Nothing was deployed outside a local sequencer, so the
  header freeze (ADR-13) is not affected.
- Cycles per operation rose by about 10 to 17% (`docs/cycles.md`). A deployer
  register is 160,109 cycles, a third-party register 294,203, still far below
  the 10,000,000 cap.
- The loader now caps a deployed program at 8 `PT_LOAD` segments and 4 MiB of
  loadable memory (`MAX_LOAD_SEGMENTS`, `MAX_LOADABLE_MEMORY`). The registry
  ELF has 4 and 309,260 bytes. A cached image is also charged for its loadable
  memory in v0.4.1. The fee numbers in `docs/cycles.md` do not include that
  charge.
- SPEL v0.8.1 writes the state type of an IDL as `state_types` (a list) and
  refuses an IDL with a `state` field. `idl/registry.json` still has the old
  key, so `scripts/check-idl.sh` reports a difference. This is a file format
  change of SPEL. The messages, events and types in the IDL are identical.
  Open: regenerate the file with `scripts/check-idl.sh --write` after review.

- Checked on a local v0.4.1 sequencer with the CLI: the loader deploy of the
  registry (chain image id equals `artifacts/image_id.txt`) and of the `hello`
  fixture, then a deployer register, a deployer update, a third-party
  register and a third-party update, all `applied`. `scripts/e2e-local.sh`
  and `scripts/cli-smoke.sh` were not run (they need a Logos Storage node).
- Known: the stock v0.4.1 sequencer does not start on a Mac whose
  `/etc/resolv.conf` has a scoped IPv6 nameserver (`fe80::...%en0`): the
  gossip actor fails with "failed to parse nameserver address". The check
  above used a scratch copy with one line changed (`with_dns_config`). It is
  an upstream issue, not ours.

Consequences:

- Everything built and tested here ran against v0.4.1 only. The rc3 numbers in
  older ADRs describe rc3.
- The note that rc3 accepts a transaction outside its validity window and never
  runs it (ADR-17) was measured on rc3 and was not measured again.

### ADR-32 Module builder 0.4.0 and storage module v3.1.1

What happened: `logos-module-builder` 0.4.0 and `logos-storage-module` v3.1.1
are the latest stable tags (checked with `git ls-remote --tags`). We moved from
0.3.3 and v3.0.2. The public surface is kept: the eleven Core Module methods
and their `.lidl`, the CLI commands, flags and JSON, the SDK API, the IDL and
the behaviour of the UI module. `pins.conf`, the three flakes with their locks,
the README table, `docs/platforms.md` and the script headers carry the new tags
(clone SHAs: builder `c1572d8f`, storage module `4ec6b55e`).

What the builder 0.4.0 changed, read in its `docs/migration.md`,
`configuration.md` and `nix-api.md`, and what it means for us:

- `interface` is now required for a `core` module that ships a plugin. We
  already declare `"interface": "cdylib"` with a committed `.lidl` (ADR-14), so
  nothing moves. The decision of ADR-14 holds at 0.4.0.
- `ui_qml` apps may run a `.rep` backend as a core module (`"backend":
  "module"`); running it in `ui-host` is deprecated. `lez_registry_ui` has no
  backend (one call funnel to `lez_registry`), so it is not touched.
- `nix run` now runs Basecamp; `mkStandaloneApp` and `logosStandalone` are gone
  from the builder. We use neither.
- Intents for core modules and `optional_dependencies` loading are new. We use
  neither.
- `rust-overlay` is still an input of the builder, so the `follows` line in
  `modules/lez_registry/flake.nix` (rustc 1.98.1, ADR-14) stays.

Checks on aarch64-darwin: `nix build .#lgx-portable` for both modules, the
manifest round trip, `scripts/check-core-lgx.sh` (dlopen and a `getConfig`
call) and the integration example all pass. The one fix: LEZ v0.4.1 added the
`system-configuration` crate to the dependency tree (libp2p network watcher).
Rust drops its link flag in a staticlib and the macOS link allows undefined
symbols, so the plugin had 34 undefined `SC*` symbols and
`check-core-lgx.sh` failed. `modules/lez_registry/CMakeLists.txt` now names the
framework, as it does for PCSC. This came with phase 1 (LEZ v0.4.1), not with
the builder.

What storage_module v3.1.1 changed for us:

- Methods we call are unchanged (`isRunning`, `loadConfigOrDefault`, `init`,
  `start`, `manifests`, `uploadUrl`, `downloadToUrl`, `exists`, `fetch`).
- `no-bootstrap-node` is gone. A config with no `network` and no
  `bootstrap-node` is a node with no bootstrap, which is what
  `scripts/storage-local.sh` wants. It no longer writes the old key.
- `stop` then `start` is not supported on one context any more (destroy, init,
  start). The Core Module's `Node` already runs `loadConfigOrDefault`, `init`,
  `start` once per process, so it is not affected.
- The bundled storage node needs `logosctl` with 3.1.1. No logos-logoscore-cli
  commit bundles it yet (`fb59b86` has v3.1.0), so CI and the local run build
  `#ctl` of `fb59b86` with `--override-input logos-storage-module
  github:logos-co/logos-storage-module/v3.1.1`. `logosctl --version` then
  prints `logos-storage-module 4ec6b55e...`, which the CI step compares with
  `pins.conf`. Drop the override once logoscore bundles v3.1.1 or later.

Scripts changed so that the end-to-end run works on a machine that already runs
a sequencer (Basecamp's `lez_core` holds 3040 and 9000) and with the stock
v0.4.1 sequencer:

- `scripts/lez-local.sh` reads `LEZ_RPC_PORT` (default 3040) and
  `LEZ_METRICS_PORT` (default 9000) and passes them as
  `SEQUENCER_RPC_LISTEN_ADDRESS` and `SEQUENCER_METRICS_LISTEN_ADDRESS`; the
  wallet config gets the same RPC port. `e2e-local.sh` and `cli-smoke.sh` point
  the CLI config and the module config at it. `STORAGE_PORT` already existed.
- The local sequencer config has no `gossip` block. One local sequencer has no
  peer, and the gossip actor fails on a scoped IPv6 nameserver in
  `/etc/resolv.conf` (ADR-31). This replaces the scratch copy of the
  sequencer used in ADR-31.

Two defects of phase 1 that the end-to-end run found, now fixed:

- The committed guest artifact did not reproduce. `artifacts/image_id.txt` was
  `3d08f851...`; a clean `scripts/build-guest.sh` (twice) and `lez-registry
  verify` both give `fbba32fe846d1ff53b4d87575bd4dd408b0841bef17c93e0bd4d858e92d77abd`
  from the same source. The two binaries differ only in the hash suffix of
  `.llvm.<n>` symbol names (4 bytes). `verify` of the registry's own entry
  returned Mismatch. The artifact is rebuilt and `docs/cycles.md` carries the
  new id. The id of ADR-31 is therefore superseded. Nothing was deployed outside
  a local sequencer.
- The step "unauthorised deployer entry" of `e2e-local.sh` funded the third
  account for the rc3 fee reserve (about 16M per reverted send). The reserve
  is about 80M on v0.4.1, so the second forced send failed with "Incorrect
  fee". The account now gets 500M.

Run on this Mac (aarch64-darwin, Docker, sequencer on 3041, storage node on
18212 with storage_module v3.1.1 in `logosctl`): `scripts/e2e-local.sh` PASS
for all 18 steps (including the Core Module in `logoscore` and `verify` to
Match), `scripts/cli-smoke.sh` PASS on a fresh chain. The UI checks of
`scripts/ui-shots.sh` pass except the greyscale step of `scripts/ui-seals.qml`,
which hangs offscreen on this machine (Qt 6.9.2 from the pinned nixpkgs, no
builder involved); that step was not shown to pass. Not run: Linux builds,
Windows, and a load in Basecamp.
