# Make your program verifiable

A verifiable program lets anyone rebuild your source and check that the result is the code on chain.
This guide shows how to prepare one. It was run on two programs: the registry itself and the `hello`
fixture. The last section says exactly what was run and what was not.

## What verify does

`lez-registry verify <program>` does these steps:

1. Read the program's entry from the registry (the deployer entry, or the third-party entry with `--third-party <author>`).
2. Read the live image id from the loader header of the program account.
3. Get the source. The normal route is the archive on Logos Storage that the entry names. Its SHA-256 must equal the one on chain. If you allow it, verify can clone `source_url` at `source_commit` instead.
4. Rebuild the guest in the pinned builder container, with the build settings stored in the entry.
5. Compare the rebuilt image id with the live one.

The report ends with one sentence: Match means the bytecode was built from this source with this builder.
It does not mean the source is safe. The report also lists build scripts and proc-macro crates in the
source, because they run code while the guest is built.

### Verdicts

| Verdict | Meaning | Exit code |
|---|---|---|
| `Match` | The rebuilt image id equals the live one and the entry's. | 0 |
| `Mismatch` | The rebuild gives another image id (or, with `--elf`, other bytes). | 1 |
| `Stale` | The entry's image id differs from the live loader header. The header was repointed after the entry was written. Nothing is rebuilt. Fix: `lez-registry update --refresh-image`. | 1 |
| `BuildFailed` | The container build failed. The report prints the path of the log. | 1 |
| `SourceUnavailable` | No usable source. Causes: no archive and git is off, the storage node is down, the CID is unknown, or the archive does not match the entry's SHA-256. The report prints the reason. | 1 |

No entry, no program at the address, or an unreachable sequencer is not a verdict. It prints `error: ...` and exits 1.
Add `--json` for a machine-readable report (the first fields are `verdict`, `reason`, `reason_code`, `recorded`, `build_log`).

### Local result and claim hash

Every verdict except `Stale` is recorded in `verified.json`, next to `config.toml`
(`$XDG_CONFIG_HOME/lez-registry/`, or `~/.config/lez-registry/`). The file is yours. Nothing is sent anywhere.
It holds one record per entry: the last result of `verify`. A deployer entry is keyed by the program id.
A third-party entry is keyed by `program:author`, so it has its own record and a third-party result is kept too.
`Stale` is not written. It is a fact about the chain, and each lookup reads it again.

A record holds public chain values (image id, commit, builder, revision), the claim hash, the verdict, a reason
code, the rebuilt image id, whether `--elf` was used, and the time of the run. `commit` and `builder` are chain
text and are cut to 128 characters. A record holds no path, URL or error text.

The claim hash is `sha256(image_id, source_commit, source_sha256, build config)`.

### The six trust states

`show` and the UI turn the record and the live chain into one of six states. One function in the SDK
(`trust_state`) does it, in this order:

| State | Meaning |
|---|---|
| `stale` | The loader header no longer holds the entry's image id. This wins over any record. |
| `match` | A record counts, and the last run rebuilt the same image id. |
| `mismatch` | A record counts, and the last run rebuilt another image id, or (with `--elf`) other bytes. |
| `build-failed` | A record counts, and the last build did not finish. Nothing is concluded about the program. |
| `source-unavailable` | A record counts, and the source could not be fetched. Nothing is concluded about the program. |
| `unverified` | None of the above: no record, no entry, no program, or a record that does not count. |

A local verdict is a fact about this machine. It is not a property of the program, and it is not on chain.
Only `match` earns the word "verified". The exit code of `verify` is 0 only for `Match`.

### Reason codes

A reason is a code from a closed list. The sentence for each code is fixed text in the SDK.

| Code | Used for | Sentence |
|---|---|---|
| `image-id-differs` | `mismatch` | The rebuilt image ID differs from the one on chain. |
| `elf-differs` | `mismatch` | The image ID matches, but the deployed program bytes differ from the rebuild. |
| `no-storage-node` | `source-unavailable` | No storage node is set up, so the source archive was not fetched. |
| `archive-not-found` | `source-unavailable` | The storage node did not return the source archive. |
| `archive-hash-differs` | `source-unavailable` | The fetched archive does not have the SHA-256 that the entry names. |
| `archive-invalid` | `source-unavailable` | The source archive did not unpack. |
| `git-off` | `source-unavailable` | The entry has no source archive and fetching from git is turned off. |
| `no-source` | `source-unavailable` | The entry names no source archive and no usable repository. |
| `git-failed` | `source-unavailable` | git did not fetch the registered commit. |
| `commit-differs` | `source-unavailable` | The repository gave a different commit from the one in the entry. |
| `local-error` | `source-unavailable` | A local file error stopped the run. |
| `other` | any | No further detail was recorded. |

`build-failed` has no code yet, because the build step returns free text and free text is not stored.
The `reason` of `verify --json` is that free text. It goes only to the person who ran the command.

### When a record counts, and when it lapses

A record counts only while all of these hold:

1. The loader header still holds the entry's image id. If not, the state is `stale`.
2. The live entry hashes to the same claim as the record.
3. For `build-failed` and `source-unavailable` only: the entry's `revision` is the one at the time of the run.

So, after an author updates the entry:

| Change | `match` and `mismatch` | `build-failed` and `source-unavailable` |
|---|---|---|
| Name, version, description, tags or IDL | Still counts. | Lapses. |
| `source_url` or `source_cid` only | Still counts. The commit and the SHA-256 bind the content. | Lapses. The author may have repaired the location. |
| Image id, commit, source SHA-256 or build settings | Lapses. It is a new claim. | Lapses. |

A record that lapses is ignored, not deleted. There is no timer. If the header returns to the entry's image
id, the record counts again.

A new run replaces the record of the entry. Two exceptions apply to a record for the same claim:

- A run that concludes nothing (`build-failed`, `source-unavailable`) does not replace a `match` or `mismatch`.
- A `match` from a run without `--elf` does not replace a `mismatch` with reason `elf-differs`.

Without these, a weaker result would erase a stronger one. An author who takes the source archive offline
would turn a recorded mismatch into a neutral state.

### What verify and show print

`verify` prints one line about the record:

| Line | When |
|---|---|
| `local mark    written (claim <16 hex>)` | A `Match` was recorded (deployer or third-party). |
| `local result  recorded (<state>)` | Any other verdict was recorded. |
| `local result  kept (an earlier <state> for this claim is on file)` | The run did not replace the record on file. |
| `local result  not recorded` | `Stale`. |

`verify --json` has the old fields and two more: `reason_code` (a code from the table, or `null`) and
`recorded` (`true` if this run wrote a record). `mark_written` stays and means a match record was written.

`show` keeps `local mark   verified at commit ...` and `local mark   none`. Both are for a current match only.
It adds `verdict      <state>`, and, when the record has a reason, `reason       <sentence>`.
`show --json` keeps `local_mark` (a current match only) and adds `verdict` (a state name) and `local_result`.
`local_result` is `null` or an object with `verdict`, `at_ms`, `image_id`, `commit`, `builder`,
`rebuilt_image_id`, `elf`, `reason` and `reason_text`. Every key is always present, and a key that does not
apply is `null`. `show` reads the deployer entry. A third-party record is read through `localMark` with
`author` (see [integrate.md](integrate.md)).

An older `lez-registry` or an older installed module can read a newer `verified.json`. It reads a failure as
"no mark" and never as a match.

## Network flags

By default verify contacts nothing except your sequencer and your storage node (see `docs/network-uses.md`).
These flags work before or after the subcommand and apply to one run. The same switches exist in the
configuration (`lez-registry config set allow_git true`, and so on).

| Flag | Effect |
|---|---|
| `--allow-git` | Clone `source_url` at `source_commit` when the entry has no archive. The checked-out commit must equal the entry's. |
| `--allow-crates-io` | Let the build container download Rust dependencies. It has an effect only if the source has no `vendor/` folder. |
| `--allow-image-pull` | Let `docker` pull the builder image. It is needed only if the image is not local. |
| `--builder-local <tar>` | `docker load` the builder image from this tarball instead of pulling it. Cannot be combined with `--allow-image-pull`. |
| `--no-git` | Never contact a git forge. Wins over `--allow-git` and the config. |
| `--offline` | `--no-git`, no crates.io, no image pull. |

The build container runs with `--network none` unless crates.io is allowed and the tree has no `vendor/`.
A source archive made by `lez-registry build --archive` holds the vendored dependencies, so a verifier
can rebuild it offline. This is the offline path: archive on your storage node, builder image already local,
`lez-registry --offline verify <program>`.

`lez-registry build` (your own checkout) allows crates.io and the image pull by default, because your own
checkout is not vendored. `--offline` closes both there too.

## Prepare a reproducible guest

Do this once per program. Examples use the `hello` fixture; replace the paths with your own.

1. **Give the guest its own workspace and lockfile (ADR-25).** The guest's `Cargo.toml` has an empty
   `[workspace]` table, and `Cargo.lock` sits next to it and is committed.
   Suppose the guest is a member of a larger workspace. A change to another crate can then move a
   dependency version in the shared lockfile. The image id changes with it.

       cargo generate-lockfile --manifest-path e2e/fixtures/hello/Cargo.toml
       git add e2e/fixtures/hello/Cargo.lock

2. **Pin the toolchain.** Commit a `rust-toolchain.toml` with an exact channel. Use the builder tag the
   registry pins (`BUILDER_TAG` in `pins.conf`, today `r0.1.91.1`). Use a tag, not a digest: `cargo risczero`
   does not accept digests.

3. **Build with `lez-registry build`, nothing else.** A host `cargo build` or `embed_methods()` gives a
   different image id than the container build, and verify uses the container build.

       lez-registry build --manifest Cargo.toml --bin hello --out .lez/build/hello

   It prints `image_id <hex>` and the path of `hello.bin`. `--out` must be empty or new. Without `--out`
   the output goes to `.lez/build/<bin>` in the checkout, so add `.lez/` to your `.gitignore`.
   `build` refuses to run when `Cargo.lock` is missing or out of date.
   Use `--builder <tag>` for another builder tag and `--features` if the guest needs features.

4. **Deploy that exact `.bin`.** Deploy the file `build` wrote with the LEZ wallet's program loader.
   Do not rebuild before deploying. The image id of the deployed program must equal the `image_id` that
   `build` printed.

       wallet program-loader deploy --elf .lez/build/hello/hello.bin --header <header account> --payer <funded account> --segments <segment accounts>

   `scripts/deploy-fixture.sh` shows the full sequence for the fixture (`HELLO_BIN=<path>` deploys a
   `.bin` you built yourself).

5. **Commit, then archive the commit.** The archive is made from a commit, not from your working tree.
   It holds `git archive` of the commit plus the vendored dependencies of the guest.

       git commit -am "guest ready"
       lez-registry build --archive --src . --commit HEAD --manifest Cargo.toml --bin hello

   It uploads the archive to your storage node and prints `cid`, `sha256` and the size in bytes.
   The archive bytes depend only on the commit and the lockfile.

6. **Write `lez-registry.toml`** (start from `examples/lez-registry.toml`). Fill in the program account,
   the `source_archive` CID and `source_sha256` from step 5, and the build block. The builder must be set;
   verify cannot rebuild an entry with an empty builder.

       program = "<program account>"
       name = "hello"
       version = "0.1.0"
       author_label = "Your Name"
       description = "What it does."
       idl = "idl.json"
       source_url = "https://example.org/your/repo"
       commit = "<full commit hash>"
       source_archive = "<cid from step 5>"
       source_sha256 = "<sha256 from step 5>"

       [build]
       builder = "r0.1.91.1"
       manifest_path = "Cargo.toml"
       bin = "hello"
       features = ""

   `manifest_path` is relative to the repository root, and `commit` is the commit you archived.
   Commit this file afterwards. It is fine that the file is newer than the archived commit.

7. **Register, with a dry run first.**

       lez-registry apply --author <your account> --dry-run
       lez-registry apply --author <your account>

   `apply` registers the entry, or sends a patch of changed fields, or prints `up to date`. A second run
   changes nothing. The account after `--author` is a public id, not a key. Exit codes: 0 done (or dry
   run, or up to date), 2 no signing key available, 3 sent but the chain did not apply it.

8. **Verify it yourself.**

       lez-registry --offline verify <program account> --elf

   Expect `Match`, exit code 0. `--elf` also compares the deployed bytes with the rebuild byte for byte.

### CI without keys (ADR-18)

CI needs no signing key. It runs:

    lez-registry build --manifest Cargo.toml --bin hello --out .lez/build/hello
    lez-registry idl push idl.json
    lez-registry apply --author <your account> --dry-run

`build` proves the guest still builds from the committed lockfile. `idl push` publishes the IDL to your
storage node. `apply --dry-run` prints what would change and sends nothing. Without a wallet it prints the
action and then `no fee quote: ...`. The signing `apply` runs on your machine, where the key is. The
program key signs once, at registration, and can then stay offline.

CI needs Docker, `cargo-risczero` and a reachable storage node (for `idl push` and `apply`).

## Common failures

| What you see | Cause | Fix |
|---|---|---|
| `Cargo.lock is missing or out of date for ...` | No lockfile, or it does not match the manifest. | Run `cargo generate-lockfile --manifest-path <guest>/Cargo.toml` and commit the result. |
| The image id changes after you touch another crate | The guest shares a workspace and a lockfile with other crates. | Give the guest its own `[workspace]` and its own `Cargo.lock` (ADR-25). |
| `Mismatch`, and your deployed id differs from what `build` prints | The deployed `.bin` came from a host build, `embed_methods()`, another builder tag, or another checkout. | Rebuild with `lez-registry build` and the entry's builder tag, redeploy, then `update --refresh-image`. |
| Image id depends on where the project sits on disk | The id embeds source paths (panic messages). Absolute paths, `file!()`, and a build script that reads the environment or the clock leak host details. | Remove them. `build` and `verify` compile in the container at fixed paths, and `build --archive` remaps vendored paths so offline and online builds agree. |
| `builder is empty` or `builder digests are not supported` | The entry's builder is empty or is a digest. | Use a tag such as `r0.1.91.1`, in the `[build]` block and `--builder`. |
| `builder image ... is not local and image pull is off` | Verify does not pull images unless you allow it. | `docker pull risczero/risc0-guest-builder:<tag>`, or `--allow-image-pull`, or `--builder-local <tar>`. |
| `BuildFailed` and a log path | The container build failed. | Read the log. A source without `vendor/` and with network off fails at dependency fetch: make the archive with `build --archive`, or pass `--allow-crates-io`. |
| `SourceUnavailable`: `no archive and git disabled` | The entry has no archive. | Add one (step 5 and `update`), or `--allow-git`. |
| `SourceUnavailable`: `archive not available` | The storage node is down or does not hold the CID. | Start the node, or re-host with `lez-registry pin`. |
| `SourceUnavailable`: `archive does not match the entry's SHA-256` | The node returned other bytes than the entry names. | Do not trust that archive. Re-upload and `update` the entry. |
| `Stale` | The loader header points at another image than the entry. | `lez-registry update --refresh-image` after you checked the deployed program. |
| `build --archive` refuses the commit | The commit already has a `vendor/` folder or `.cargo/config.toml`. | Remove them from the commit. The archive adds its own. |
| `build` changes `git status` | Output went to `.lez/build` in the checkout. | Add `.lez/` to `.gitignore`, or pass `--out` outside the repository. |

## What a Match does not prove

- That the source is safe. Read it. The report lists build scripts and proc macros so you know where to look first.
- That the IDL describes the program. The IDL is checked against its on-chain hash (`idl check`), not against the code.
- That the deployer is who they say. The entry is signed by the key of the program account, nothing more.
- That the program is the only one with this source. Anyone can deploy the same bytes.
- That the registry saw this check. The result is local to your machine.

## What was tested

`e2e/verify-guide.sh` runs the steps above on a local stack: a standalone sequencer and a Logos Storage node,
both started from scratch and stopped at the end. It takes about 10 to 15 minutes and needs the same tools as
`scripts/demo.sh` (see `docs/demo.md`). Last run: all steps PASS, final line `VERIFY-GUIDE: PASS`.

Two programs went through it:

- **The registry** (`program/methods/guest`, the committed commit `HEAD`).
- **The `hello` fixture** (`e2e/fixtures/hello`, copied to a fresh git repository so it is a real checkout of its own).

For each program, these commands ran and gave the result shown:

| Command | Result |
|---|---|
| `build --manifest ... --bin ... --out ...` | Image id printed. For the registry it equals `artifacts/image_id.txt`. For `hello` it is the same id (`16178c95...`) in two different directories. |
| Deploy of that exact `.bin` through the wallet program loader | The id the chain holds equals the build's id (checked for `hello`; the registry uses the committed `artifacts/registry.bin`, which the build reproduces). |
| `build --archive --src ... --commit HEAD ...` | Archive uploaded to the local storage node, CID and SHA-256 printed. |
| `apply --dry-run` before registering | Prints `register: <name>`. |
| `apply`, then `apply` again | `applied`, then `up to date`. |
| `idl push`, then `apply --dry-run` after registering | CID printed, then `up to date`. |
| `--offline verify <program> --elf` | `Match`, exit code 0. Source came from the Logos Storage archive, the deployed ELF was identical to the rebuild, and a local mark was written. |
| `show <program>` | Reports the local mark. |

Two failure paths also ran, on `hello`:

- `verify --builder-local <missing tar>` gave `BuildFailed`, exit code 1.
- `--offline verify` with the storage node stopped gave `SourceUnavailable`, exit code 1.

Also run by hand, outside the script, on the `hello` fixture:

- `build` twice, in two directories, gave the same image id.
- `--offline build` of a checkout without `vendor/` failed in the container at the dependency fetch.
- `build` on a copy without `Cargo.lock` failed with `Cargo.lock is missing or out of date`.

**Not run here:**

- `Mismatch` and `Stale` on a live stack. Both are covered by unit tests in `sdk/src/verify/mod.rs` only.
- The six trust states and the recorded results on a live stack. They are covered by unit tests in
  `sdk` (`marks`, `verify`, `resolve`), `ffi` (all six states through `resolveProgram` and `localMark`) and
  `cli` (the `verify` and `show` lines). `scripts/cli-smoke.sh` has new checks for `recorded`, `reason_code`
  and `verdict`, and it passes `bash -n`, but it was not run since they were added. A rebuilt mismatch,
  a failed build or an unavailable source was not recorded and read back on a live stack, and no Basecamp
  run has read a failure record.
- `--allow-git`, `--allow-crates-io`, `--allow-image-pull` and `--builder-local` with a real tarball.
  The code paths are read from the source. `--allow-crates-io` was used implicitly by `build` (it is the default there).
- `verify --third-party` and the lapse of a record after an update, on a live stack. Unit tests cover both.
- The CI steps as a CI job. The same commands ran on the local stack, with a wallet present, so the
  "no wallet" output of `apply --dry-run` (`no fee quote: ...`) was not seen.
- The testnet. It is not public yet (see `docs/demo.md`).
- The guide was not run on programs from `lez-programs`, and not by anyone other than its author.
