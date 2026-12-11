# Design rationale

This page explains why the registry is built the way it is. It is short on purpose. Choices carry an ADR number.
All ADRs, ADR-01 to ADR-25, are in [decisions.md](decisions.md), with the rejected options and the spike
evidence. This page gives the reasoning in prose.

Related guides: [sdk.md](sdk.md) (Rust library), [verify.md](verify.md) (rebuild and compare),
[integrate.md](integrate.md) (use the registry from a Logos app), [demo.md](demo.md) (run it end to end).

## What the registry is

It is one program on the Logos Execution Zone (LEZ). It maps a program ID to a name, a version, an author, a
pointer to the IDL, a pointer to the source and the settings needed to rebuild the program. Around that program sit
an SDK, a command line tool (`lez-registry`), a Logos Core Module (`lez_registry`) and a Basecamp UI module.

Everything else on this page follows from three limits:

- Chain state is expensive, so the chain holds pointers and hashes, not files.
- Nobody should have to trust a server, so there is none. Clients read the chain and a storage node they run.
- A registry entry is a claim. It becomes a fact only when someone rebuilds the source and gets the same bytes.

## 1. What the registry stores

### Two kinds of entry

A **deployer entry** is written by the holder of the key of the program account `P`. The registry program only
accepts it when the protocol reports that `P` itself signed the transaction (`is_authorized` on `P`). The loader
required the same signature when `P` was deployed, and that is the one deploy-time fact the chain keeps. We
considered other ways to prove "this author deployed this program" and rejected them: the chain does not keep the
fee payer of a deploy, an off-chain attestation service is ruled out by the prize, and an `author` field alone
proves nothing (ADR-02). We confirmed on a local sequencer that a signature on `P` reaches a later hop of the same
transaction, and that without it the write fails.

A **third-party entry** is written by any account `A` about any program `P`. It does not need `P`'s key. It is
stored at an address derived from `P` and `A`, so each author gets one entry per program and one author cannot
overwrite another. Clients show deployer entries first and label third-party entries as claims by their author.

### What the chain cannot check

The registry cannot read loader state. The loader accepts write messages only. So the program cannot confirm that
`P` holds code, or which image ID it has. The SDK does that read off chain (`(P, LOADER)`) and reports one of
`not_a_program`, `fresh` or `stale`. Entries for addresses with no program are flagged and listed last (ADR-20).
The order uses facts only. It is not a score.

### Enumeration with linked lists

Clients need to list entries without an indexer service. The program keeps three singly linked lists:

- a global list, with its head and count in a `Root` record;
- a list per author;
- a list per program for third-party entries.

Each entry holds a pointer to the previous one. A client reads the head and walks back, one read per entry, and
caches the result in a local index file for search. We rejected four alternatives (ADR-04):

- Node-side indexer events: nodes keep none by default.
- Numbered index slots: every account a transaction touches must be named before it runs, so two people who
  register at once would collide.
- A hosted indexer: the prize forbids a central service.
- Block scans: the cost has no bound.

The linked lists need only accounts known in advance, so concurrent registrations do not break each other. The price
is a sequential walk, fine for hundreds of entries. Batching reads is the first upgrade.

### Updates: author only

Only the account recorded as `author` can change an entry. The check runs where the entry lives, against the
signer the protocol proved, not against a field the sender supplies. A patch can change version, description, tags,
author label, IDL and source pointers, image ID and build settings. It cannot change the kind, the program, the
author, the name, the creation time or any list pointer.

The name is fixed and not unique (ADR-10). A uniqueness rule needs someone to settle squatting disputes, and that
is curation. Search results always show the program ID and the entry kind next to the name. Moving an entry to a new
author is left for a later version (ADR-09), because a singly linked per-author list cannot do it cleanly.

### Timestamps without a clock program

Every entry records when it was registered and last updated. The client sends the current time. The first hop
turns it into a validity window, `[now, now + 10 minutes)`, and the chain refuses the transaction outside that
window. We tested this on a local sequencer: one hour early or one hour late never executed. Reading a clock
program would be exact but needs one more hop and a re-entrant handler (ADR-05). Ten minutes of slack does not
matter for a registry.

A wrong local clock makes writes fail silently, so `lez-registry doctor` checks the clock against the latest block
time.

### Public messages only at the transaction root

`Register` and `Update` are refused when they arrive as a nested call from another program (ADR-16). The reason is
a measured one: one signature authorises an account for every hop of the transaction. A program that the user calls
for another reason could otherwise send `Update` to the user's author account and pass the check. The cost is that a
program cannot register through composition. Internal messages sit in a second enum, so a root call can never
decode as one.

## 2. Framework choice (ADR-01)

The prize text says "built with SPEL" and "IDL generated via SPEL". The pinned LEZ tag is `v0.4.1` (SPEL `v0.8.1` pins the same tag). SPEL's 0.4
line has no guest framework: its macros and examples were retired. We tested what does work on that branch.
`generate-idl` and `inspect` work. `deploy` and `send` failed against rc3 (a segment count error and a rejected
request). That test was not repeated against v0.4.1; `scripts/e2e-spel-send.sh` is the recheck.

We chose a hybrid:

- The on-chain program is a thin `actor_entrypoint!` wrapper on `lee_core`. All rules live in one crate,
  `registry_core`, which the SDK also uses, so layouts and rules cannot drift between chain and client.
- `idl/registry.json` is the unmodified output of stock `spel generate-idl`. CI regenerates it and fails on any
  difference. The end-to-end test reads a registry entry with stock `spel inspect` and that IDL.
- We deploy with the LEZ wallet and write with our SDK on the LEZ wallet library.

We rejected a private IDL generator (works, but it is not SPEL and nobody else reads the format), a patched fork of
SPEL (must be redone at every LEZ tag and nobody can reproduce it), and waiting for SPEL (blocks everything on a
draft). If a SPEL release pins v0.4.1 or a newer tag and `deploy` and `send` work, `spel send` can become a second client. The wrapper is the only file
a future SPEL guest framework would touch. We do not claim more than this: the program is an actor program, and the
IDL is generated by SPEL.

## 3. Why the IDL and source archive are not on chain

The chain stores a Logos Storage content ID (CID) and a SHA-256 for each, never the bytes (ADR-03, ADR-06).

- Cost: an entry is at most 2,340 bytes (about 2.3 KiB, layout 2 with the listing pointer) and is written once. An IDL or a source archive would grow every write and the
  prize forbids it. Measured in [cycles.md](cycles.md): registering a deployer entry takes 160,109 cycles over
  three hops, and a third-party entry takes 294,203 over four, against a cap of 10,000,000 per transaction.
- Integrity: the 32-byte hash makes off-chain content tamper-evident. The client downloads by CID, checks the hash
  before it parses anything, and ignores content that does not match. The CID is only a locator.
- Source: we store both a repository URL with a commit and a storage archive with its hash. The URL is for people.
  The archive, with vendored dependencies, lets anyone rebuild after the forge copy is gone. URL only is the weakness
  the prize names. Storage only loses the history and the readable link.

We also keep verdicts, attestations and any verifier list off chain. Anyone can recompute a verdict.

A read never fails because storage fails. If the IDL cannot be fetched, the entry still shows, with the IDL marked
`Unresolvable`, `HashMismatch` or `ParseError`.

Storage access (ADR-15) is one small `Blobs` trait: the SDK and CLI run the user's `logosctl`, the Core Module calls
`storage_module`, and tests use memory. We shipped no HTTP bridge.

## 4. Reproducible builds and verify

A `Match` is the only thing the registry shows as a fact. `lez-registry verify <program>` follows
[verify.md](verify.md):

1. Read the entry and the live loader header.
2. Fetch the source (the archive first, with its hash checked), or clone it if the user allows git.
3. Rebuild the guest in the pinned builder container, with no network, a read-only source mount and a non-root user.
4. Compare image IDs.

The five verdicts of a `verify` run are `Match`, `Mismatch`, `Stale` (the entry names an image the live header no longer holds),
`BuildFailed` and `SourceUnavailable`. A `Match` is printed with what it does not prove: the source is not
declared safe, build scripts and proc macros are listed because they run during the build, and the IDL is checked
against its hash, not against the code.

`verify` writes the result of each run to a file on the user's machine, `verified.json`: `Match`, `Mismatch`,
`BuildFailed` and `SourceUnavailable`. `Stale` is not written, because it is a live fact. One record is kept
per entry, and a third-party entry has its own record. A record stores a hash over the image ID, the commit,
the archive hash and the build settings. It counts only while the live entry and header give the same values
(ADR-19). A mark keyed by image ID alone would survive an update that points to different source.
A failed build or an unavailable source also lapses when the entry is updated, because it concludes nothing.

The SDK turns the record and the live header into one of six trust states: `match`, `mismatch`, `stale`,
`build-failed`, `source-unavailable` and `unverified` (ADR-26). Only `match` is "verified". A failure is never
shown or stored in a way that reads as a match, and an older client that reads the file sees "no mark".
The result is a fact about this machine. It is never written to the chain. See [verify.md](verify.md).

For the image ID to be reproducible, the guest is its own Cargo workspace with its own lockfile (ADR-25). We found
that adding host crates to a shared lockfile had moved the guest's dependency versions and its image ID. `rebuild`
now refuses a missing or stale guest lockfile, so a build cannot use versions that are not committed.

We rejected a verification service (central), an on-chain build proof (not feasible), and trusting a published hash
(it says nothing about the source).

## 5. Layers

Three kinds of client sit on one SDK: the Basecamp UI through the Core Module, the CLI, and third-party code.

- `registry_core` has no host dependencies. The guest and the SDK both compile it.
- `registry_sdk` is the one place with client behaviour: resolve, list, search, register, update, IDL, verify.
  The CLI and the Core Module hold no rules (ADR-11). Five independent apps should show one behaviour, not two.
- The Core Module is a thin Rust crate behind the Logos module builder's contract (ADR-14). A committed
  `.lidl` file names eleven methods, and each method forwards to the same call function that the C ABI uses, so both
  paths return equal replies. We rejected deriving the contract from a Rust trait because the generator turns
  `resolveProgram` into `resolve_program` and the module would then expose two spellings.
- The UI never talks to the chain or to storage. It calls the Core Module through one function. The reply carries a
  ready `label` so that different UIs show the same facts in the same words (ADR-24).
- The Core Module is read-only in v1 (ADR-12). Register and update go through the SDK and the CLI, and the UI shows
  the exact command. We did not confirm that the wallet module can send a multi-signer write with declared accounts
  on 0.4.

## 6. Writes are checked by reading back

A refused transaction still returns a hash and fails silently, so a hash proves nothing (ADR-17). The SDK
simulates first and shows the fee. `--dry-run` sends nothing. After a send it reads the entry back and reports
`Applied`, `NotApplied` or `Unknown`. One retry follows a `NotApplied`. A retry is safe because a repeated
`Register` fails with `SlotTaken` and a repeated `Update` writes the same fields. `lez-registry apply` reads a
manifest in the program repository and does only what is missing (ADR-18). CI runs it as a dry run with no key.

## 7. Trust boundaries

Treat everything that comes from the network as untrusted input.

| Source | What we assume | What we do |
|---|---|---|
| Entry text (name, description, tags, URLs) | Written by anyone who paid a fee | Shown as the author's claim, never as fact. Printable ASCII name checked on chain. The UI renders chain text as plain text, never rich text |
| Entry bytes | May be malformed or from a newer layout | Strict decode on the client, trailing bytes refused, "unsupported layout" shown instead of a crash |
| IDL from storage | May be swapped or hostile | Size and depth caps, no evaluation, hash checked before parse, mismatch reported and not used |
| Source and builder image | May run hostile build code | Container with no network, read-only source, non-root, fresh output folder. The builder can be pinned by digest. Build scripts are listed in the report |
| Sequencer | The user's choice | Not defended in v1. A sequencer that lies about state is out of scope. The README says so |
| Signing keys | Held by the LEZ wallet | The CLI uses the wallet key store and never invents keys. No key material is in the repository |

More threats and their mitigations:

- A fake deployer entry fails the `is_authorized` check on `P`. The end-to-end test and demo include an
  unauthorised attempt that must fail.
- A forged internal message fails the root-only rule. Every record starts with a tag byte, so records cannot be confused.
- A header repointed after verification makes the status `stale`, and the local record stops counting.
- `stats` groups by image ID, so one binary at many addresses does not inflate counts.
- Look-alike names are not arbitrated. Program ID and kind are always shown, and entries with no program go last.
- Spam costs a fee per entry. There is no delisting. Clients filter locally.

Privacy: the software sends no analytics. It contacts the user's sequencer and storage node. Git, crates.io and the
builder image registry are contacted only when the user allows it, each with an off switch
([network-uses.md](network-uses.md)).

## 8. Failure behaviour

Reads degrade, they do not fail. With no sequencer, reads use the local index and say how old it is, and writes
fail with a clear message. With no storage node, lookup and search still work and the IDL shows as unavailable.
An address with no loader header shows as `not_a_program`. A refused transaction is mapped to a short reason.
`BuildFailed` keeps the log path (printed to the person who ran `verify`, never stored). Both it and `SourceUnavailable` are recorded as results. `SourceUnavailable` keeps the entry. A cache from before a
network restart is dropped and rebuilt (ADR-21).

## 9. What we chose not to do

- No hosted service of any kind: no indexer, verifier, mirror or snapshot.
- No built-in trusted list (ADR-08). A user can add account IDs to `trusted_publishers` in their own config, and
  the UI labels entries by those accounts. The list is empty by default and no release ships it filled. A hard-coded
  list is a central trust root. No mechanism at all leaves a user who trusts an auditor without help.
- No name uniqueness, delisting or arbitration of look-alikes.
- No authorship transfer, and no decoding of a program's messages with its IDL. Both are later work.
- No wrapping of deployment (the LEZ wallet deploys), no `spel deploy` or `spel send`, no SPEL crate in the guest or SDK.
- No registry header freeze yet. The header stays mutable until submission so a bug in the adoption window does not
  strand every entry at a dead program ID (ADR-13). Then it is to be frozen, so the operator cannot change rules under
  registered users. Layouts carry a version byte and messages are append-only, so a fix in place is possible until then.

## 10. Borrowed ideas

Nine records (ADR-16 to ADR-24) started from ideas seen in the public submission
`jefdiesel/lez-program-registry`. They are: root-only public messages, simulate-then-verify writes, a project
manifest with idempotent `apply`, claim-bound local marks, look-alike flags from facts, cache discipline, `doctor`,
a self-grading demo, and a label in the resolve reply. We read that submission for ideas only. We reused no code
or text. Each record gives our own reason. Where our evidence differed, the design differs too. Two examples are the
spike on signature scope and the silent failure of an out-of-window transaction.
[decisions.md](decisions.md) credits each idea and lists the ideas we declined.

## 11. Known limits

State plainly, so a reader can weigh the work.

- **No public testnet.** LEZ testnet 0.4 is not public. Everything was run on a local standalone sequencer at
  `v0.4.1`, so there is no testnet deployment and no public entries. `scripts/demo.sh --testnet` is read only.
  Pins must be re-checked when a new tag appears.
- **CI has not run on a hosted runner.** The workflows in `.github/workflows` exist, but the repository has no remote.
  The checks were run locally, so the two-runner reproducibility check and the Linux module build in CI are
  unconfirmed.
- **Verify was not exercised on every path.** `Mismatch` and `Stale`, and the recording of every verdict, are covered by unit tests, not on a live stack.
  The `--allow-git`, `--allow-crates-io`, `--allow-image-pull` and `--builder-local` paths were not run with real
  inputs. See the end of [verify.md](verify.md).
- **SPEL is client side only.** On the 0.4 branch there is no SPEL guest framework, and `deploy` and `send` do not
  worked against rc3. Our reading of "built with SPEL" is the hybrid in section 2. We plan to ask the prize maintainers
  to accept it.
- **Read-only module.** Register and update are not available inside the Core Module in v1.
- **Platforms.** The modules are built for Linux and macOS. Windows and Android are not built and untested
  ([platforms.md](platforms.md)). Rebuild verification needs a container runtime, so it is desktop only.
- **Storage availability.** Content stays available only while a node that holds it is running. We tested one node.
  Publishers keep a node up and integrators pin what they depend on. Persistence rules on testnet 0.4 are unknown.
- **A module that depends on `lez_registry`.** We have not tested how a host installs `storage_module` for a consumer
  module ([integrate.md](integrate.md)).
