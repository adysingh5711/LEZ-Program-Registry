# Rust SDK (`registry_sdk`)

`registry_sdk` is the client library for the LEZ program registry. The CLI and the Core Module both call it.
Use it to turn a program ID into its name, version, kind, freshness and IDL.

The worked example is `sdk/examples/resolve.rs`.

## Add the dependency

The crate lives in this repository, in `sdk/`. Until a release is tagged, use a path dependency:

```toml
[dependencies]
registry_sdk = { path = "../lez-program-registry/sdk" }
```

After the first tag, use `registry_sdk = { git = "<repository url>", tag = "<tag>" }`. The URL and the tag are not
fixed yet.

The SDK pins the LEZ crates at `v0.4.0-rc3` (see `pins.conf`). Your project must use the same tag, or Cargo will
resolve two copies of the LEZ types.

## Quickstart

No network needed. This plants one program in memory and resolves it:

```sh
cargo run -p registry_sdk --features test-util --example resolve -- --demo
```

```text
name: counter
version: 1.0.0
kind: deployer
freshness: fresh
IDL: {"instructions":[],"name":"counter"}
```

Against a real sequencer, start the local stack and deploy the registry first (see `docs/demo.md`):

```sh
scripts/lez-local.sh start && scripts/deploy.sh local
cargo run -p registry_sdk --example resolve -- $(cat .lez/local/registry_id)
```

That resolves the registry's own entry. Flags: `--sequencer URL`, `--storage DIR` (the `logosctl` config dir),
`--registry ID`. A flag overrides the config file. Without a config file the example uses the local stack under the
current directory (`Config::local`).

## The example, step by step

1. **Config.** `config_path()` gives `$XDG_CONFIG_HOME/lez-registry/config.toml`, or `$HOME/.config/lez-registry/config.toml`.
   `Config::load(path)` reads it. A missing file gives defaults. A malformed file is an error.
   If there is no file, the example calls `Config::local(Path::new("."))`.
2. **Program ID.** `parse_id(text)` turns a base58 string into a 32-byte `Id`. It returns `None` for anything else.
3. **Clients.** `RpcChain::new(&cfg.sequencer_url)` talks to the sequencer. `CtlBlobs::new(&cfg)` talks to Logos
   Storage through `logosctl`.
4. **Resolve.** `resolve(&chain, Some(&blobs), &cfg, program)` reads live state and returns a `Resolved`.
5. **Print.** The example reads these fields:
   - `entry`: the deployer entry (`Option<Entry>`). `None` means the program is not registered.
   - `kind_name(entry.kind)` and `freshness_name(r.freshness)` give the wire names.
   - `idl`: an `IdlStatus`. The example prints the JSON, or `IDL unavailable (<reason>)`.

An IDL failure never fails `resolve`. The name, version and freshness still come back.

The same function works with any `Chain` and any `Blobs`. The `--demo` mode passes `MemChain` and `MemBlobs`, so the
example runs without a node. `MemChain` is behind the `test-util` feature.

## `Resolved`

| Field | Meaning |
|---|---|
| `entry` | The deployer entry. `None` if there is none. |
| `kind` | `Some(Kind::Deployer)` or `Some(Kind::ThirdParty)`. `None` if there is no entry. |
| `freshness` | See the table below. `None` if there is a loader header but no entry. |
| `third_party_count` | Number of third-party entries about this program. |
| `header_immutable` | The loader header is immutable. `false` if there is no header. |
| `unsupported_layout` | `Some(n)` if the registry holds a layout this client does not read (older or newer). `entry` is then `None`. For a newer layout, update the SDK. |
| `idl` | `IdlStatus`. `NotConfigured` if there is no entry. |

`Resolved::label(result)` returns a `Label`: one line of facts (`text`, `kind`, `freshness`, `verdict`, `verified`) a
UI can show as is. `result` is an `Option<&Mark>`: pass what `result_for` returned. `verdict` is one of the six
trust-state names. `verified` is `true` only when `verdict` is `match`.

## `Freshness`

`freshness_name` gives the wire name. The UI text is what the Basecamp module shows.

| Value | Wire name | Meaning | UI text |
|---|---|---|---|
| `Some(Fresh)` | `fresh` | The loader header's image ID equals the entry's. | "Current, read live". From the cache: "Current, local index N old". |
| `Some(Stale)` | `stale` | The header was repointed after the entry was written. | "Stale" |
| `Some(NotAProgram)` | `no-program` | No loader header at the account. | "Not a program" |
| `None` | `unknown` | A header exists but no entry to compare. | "Freshness unknown" |

## `IdlStatus`

The bytes are checked against the SHA-256 on the entry before use. A verified copy is kept in
`$XDG_CACHE_HOME/lez-registry/blobs` (or `$HOME/.cache/...`) and read first next time.

| Value | Meaning | What a UI shows |
|---|---|---|
| `Available(Value)` | Hash matched, JSON parsed. | The IDL. |
| `Unresolvable(reason)` | No CID on the entry, content over 1 MiB, or the node did not give the content. | "IDL unavailable" and the reason. |
| `HashMismatch` | The content is not what the entry's SHA-256 names. | "IDL unavailable" and "content does not match the on-chain SHA-256". Do not show the content. |
| `ParseError(reason)` | Right hash, but not JSON, or nested deeper than 64 levels. | "IDL unavailable" and the reason. |
| `NotConfigured` | No storage client and nothing in the cache, or no entry. | "IDL unavailable" and "no storage client configured". |

Show the metadata in every case. "IDL unavailable" is not a trust failure.

## Reads

| Call | Does |
|---|---|
| `resolve(chain, blobs, cfg, program)` | Live: entry, kind, freshness, IDL. |
| `resolve_or_cache(chain, blobs, cfg, program)` | `resolve`, but on a network error answers from the local index. Returns `(Resolved, Source)`. |
| `sync(chain, cfg, full)` | Builds or refreshes the local index of the global list. `full: true` starts over. Returns `Index`. |
| `list(chain, cfg, full)` | `sync`, falling back to the cached index. Returns `(Index, Source)`. |
| `search(&index, &Query { name, author, tag })` | Filters the index. Returns `Vec<Hit>`. An empty `Query` lists all. `Hit.live_image_id` is the loader header's image id as the row last read it. |
| `rows(chain, cfg, full, &Query)` | `list`, then `search`, as `Vec<Row>` with a verdict (see [List rows](#list-rows)). Returns `(Vec<Row>, Source)`. `rows_at` takes the index and mark file paths. |
| `by_author(chain, cfg, author)` | Live: entries written by one account, newest first. |
| `third_party(chain, cfg, program)` | Live: third-party entries about one program, newest first. |
| `fetch_idl(blobs, &entry)` | The IDL step of `resolve` on its own. |
| `stats(&index, &exclude, verified)` | Counts: total, authors, image IDs, deployer and third-party, per month, verified. |
| `stats_with_marks(&index, cfg, &exclude)` | `stats` using the local marks on this machine. |
| `local_mark(cfg, &entry, live_image_id)` | The local mark for an entry that matched a rebuild, if it still holds. A match only. |
| `local_result(cfg, &entry, live_image_id)` | The local record of the last `verify` run for an entry, whatever its verdict, if it still counts. |
| `result_for(cfg, &resolved)` | `local_result` for the entry of a `Resolved`. `None` unless the entry is fresh. |
| `trust_state(freshness, result)` | The one function that gives a `TrustState`. `stale` wins, then the verdict of a record that counts, else `unverified`. |
| `result_json(&mark)` | The JSON of a record with nine keys, as `local_result` in the FFI reply (see [integrate.md](integrate.md#local-verdict)). |

`search` orders hits by fact, not by score: programs with a loader header first, then deployer before third-party,
then newest first.

### List rows

`Row` has `entry`, `no_program` and `verdict: Option<TrustState>`. `None` means `verified.json` could not be read, and
the FFI reply then leaves the `verdict` key out (see [integrate.md](integrate.md#list-rows)).

`rows` loads the mark file once, with `Results::load`. `Results::recorded(&entry)` says whether a record is on file
under the entry's key. `Results::counted(&entry, live_image_id)` gives the record only if it still counts. The
verdict of a recorded row comes from `trust_state` and `counted`. A row with no record is `Unverified`.

On a live walk that is not `full`, `rows` reads every recorded row again with `recheck_at(chain, cfg, &mut index,
&seqs, path)`: 2 chain reads for each row, the entry and the loader header. It replaces the rows only if all reads
succeed, and it does not move `synced_at`. A cache answer runs no check, so its verdicts are as of the index.
`full: true` already reads every row, so it skips the second read.

## Writes and verification

These need a wallet (`Wallet::open(cfg, author)`, with `LEE_WALLET_HOME_DIR` set to the wallet folder). They are used by the CLI.

| Call | Does |
|---|---|
| `quote(cfg, sub, &RegisterArgs)`, `quote_update(cfg, sub, &UpdateArgs)` | Dry run. Sends nothing. Returns a `Quote` with the fee. |
| `register(chain, cfg, sub, &RegisterArgs)`, `update(chain, cfg, sub, &UpdateArgs)` | Send, then read the entry back. Returns a `Receipt { tx, effect }`. |
| `publish_idl(blobs, bytes)` | Upload the canonical IDL. Returns `(Cid, sha256)`. |
| `upload_archive(blobs, bytes)` | Upload a source archive as is. |
| `publish_listing(blobs, &ListingSource, base)` | Check, then upload the icon, the screenshots and the canonical manifest. Returns `(Cid, sha256)`. See [Listings](#listings-author-side). |
| `verify(cfg, chain, blobs, program, &Opts)` | Rebuild from source and compare. Returns a `Report` with a `Verdict`. It records the result (see below). |
| `set_result(cfg, &entry, &Outcome, at_ms)` | Record one result in `verified.json`. Returns `Ok(None)` when the record on file was kept. |

A transaction hash proves nothing on rc3. Read `Receipt::effect`: `Applied`, `NotApplied` or `Unknown`.
`Verdict` is `Match`, `Mismatch`, `Stale`, `BuildFailed` or `SourceUnavailable`.
`Match` means the bytecode was built from this source with this builder. It does not mean the source is safe.

### Listings (author side)

The reader side is `fetch_listing`. The author side is in `registry_sdk::author`. The full guide for authors is
[listing.md](listing.md).

| Call | Does |
|---|---|
| `ListingSource::load(path)` | Reads a TOML file, or a folder with `listing.toml` or `lez-registry.toml`. Returns the source and the folder its paths are relative to. |
| `check_listing(&src, base)` | Offline. Reads the files and applies every limit and the icon check. `Err(SdkError::Config)` holds one line per problem, each starting `listing: `. `Ok` is a `Checked` with the sizes. |
| `check_manifest(bytes)` | Offline. Checks a finished manifest as a reader would. |
| `publish_listing(blobs, &src, base)` | `check_listing`, then uploads. A bad icon fails before the first upload. Returns the pair for the entry. |
| `plan_listing(blobs, &src, base, current, cache, dry)` | The `ListingChange` that `apply` wants. It compares by hash and reuses the CID of a file the current manifest already names. With `dry` it uploads nothing and returns a placeholder CID. |

`ListingChange` is `Leave`, `Set(cid, sha256)` or `Clear`. `change.on_patch(&mut patch)` puts it on an `update` patch.
`change.for_register()` gives the pair for `EntryFields`. A `Manifest` (the `lez-registry.toml` file) has an optional
`listing: Option<ListingSource>`, and `plan(..., &ListingChange)` turns it into the transaction that is still missing:
a `Set` with the same hash as the entry is no change, and `Clear` on an entry with no listing is no change.

### Local results

`verify` records every verdict except `Stale` in `verified.json` (see [verify.md](verify.md)). `Report` has two
fields for it: `reason: Option<Reason>` (set for a `Mismatch` and for `SourceUnavailable`) and
`mark: Option<Mark>`, the record this run wrote. `mark` is `None` for `Stale`, and when the record on file was
kept. `VerifyError` is a struct with `reason: Reason` and `detail: String`. `detail` is free text for the person
running the command and is never stored.

| Item | What it is |
|---|---|
| `TrustState` | `Match`, `Mismatch`, `Stale`, `BuildFailed`, `SourceUnavailable`, `Unverified`. `name()` gives the wire name (`match`, `mismatch`, `stale`, `build-failed`, `source-unavailable`, `unverified`). Unknown text reads as `Unverified`. |
| `Reason` | A closed list of reason codes (`ImageIdDiffers`, `ElfDiffers`, `NoStorageNode`, `ArchiveNotFound`, `ArchiveHashDiffers`, `ArchiveInvalid`, `GitOff`, `NoSource`, `GitFailed`, `CommitDiffers`, `LocalError`, `Other`). `name()` gives the code, `text()` gives a fixed sentence. `Reason::ALL` lists them. Unknown text reads as `Other`. |
| `Outcome` | What a run concluded, for `set_result`: `verdict`, `reason`, `rebuilt_image_id`, `elf`. `Outcome::matched(rebuilt)` is a plain match. |
| `Mark` | One record: `image_id`, `commit`, `builder`, `at_ms`, `claim`, `verdict`, `subject`, `reason`, `rebuilt_image_id`, `elf`, `revision`. |
| `key(&entry)` | The slot of an entry in the file: `hex(program)`, or `hex(program):hex(author)` for a third-party entry. |

Fields of `Mark`:

| Field | Meaning |
|---|---|
| `claim` | Hex of the claim hash for a `match`. Empty for every other verdict, so a client that knows only this field reads "no mark". |
| `subject` | Hex of the claim hash the run was about. Empty in old files, which means "use `claim`". |
| `verdict` | A `TrustState`. Old files have none, and read as `Match`. |
| `reason` | A `Reason`, or absent. |
| `rebuilt_image_id` | Hex, or absent. Set when the rebuild finished. |
| `elf` | `true` if the run also compared the deployed bytes. |
| `revision` | The entry's `revision` at the time of the run. A `build-failed` or `source-unavailable` record lapses when it moves. |
| `commit`, `builder` | Chain text, cut to 128 characters when written. |

`set_mark` and `local_mark` still exist. `set_mark` records a match and returns an error if a stricter
`elf-differs` result for the same claim is on file. `local_mark` is `local_result` filtered to a match.
`stats_with_marks` counts matches, third-party entries included.

## Errors

Every SDK call returns `Result<_, SdkError>`.

| Variant | Meaning |
|---|---|
| `Rpc(text)` | The sequencer was unreachable, or it answered with an error. |
| `Decode(text)` | A stored record does not parse, or is the wrong kind. |
| `UnsupportedLayout(n)` | A record layout older or newer than this client. For a newer one, update the SDK. |
| `Storage(text)` | Logos Storage failed. |
| `Tx(reason)` | The registry refused a transaction. `tx_reason(panic_text)` maps a guest panic to a short sentence. |
| `Config(text)` | Bad config, or a missing path or folder. |
| `Build(text)` | A container build or image ID step failed. |
| `Offline` | A write was asked for with no sequencer. |

`resolve` returns `Rpc` when the network is down. Use `resolve_or_cache` to get an answer anyway.

## Offline mode

`resolve_or_cache` and `list` try the sequencer first. Only an `Rpc` error falls back to the local index, and only
if the index was ever synced. Otherwise you get the original error.

The `Source` value says which one you got: `Source::Live`, or `Source::Cache { age_secs }`. Show the age.
From the cache, `header_immutable` is `false`, because the index does not store it.

The SDK sends no telemetry. `DISCLOSURES` lists every optional network use besides your own sequencer, and the
switch that turns it off.

## Address derivation

The SDK does not re-export these. Add `registry_core` (same repository, `program/registry_core`) to read state
yourself.

| What | Where it lives | How to get it |
|---|---|---|
| Deployer entry for program `P` | Actor `(P, registry)`. The program account itself. | `entry_addr(&registry, Kind::Deployer, &P, &author)` returns `P`. |
| Third-party entry by author `A` about `P` | The registry PDA with seed `sha256("lpr:tp:v1" \|\| P \|\| A)`. | `entry_addr(&registry, Kind::ThirdParty, &P, &A)`, or `pda(&registry, &tp_seed(&P, &A))`. |
| Root (global list head and count) | The registry PDA with seed `sha256("lpr:root:v1")`. | `root_addr(&registry)`, or `pda(&registry, &root_seed())`. |

`entry_addr` and `root_addr` are in `registry_core`. `pda`, `tp_seed` and `root_seed` are in `registry_core::seeds`.
Read the state of an address with `Chain::get_actor_state(account, registry_id)`, then `registry_core::decode_record`.
The loader header of a program is at actor `(P, LOADER_ID)`, where `LOADER_ID` is `[0xFE; 32]` (`registry_sdk::loader`).
