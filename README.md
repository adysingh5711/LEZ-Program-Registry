# LEZ Program Registry

An on-chain registry for programs on the Logos Execution Zone (LEZ). It maps a program ID to a name, an author,
pointers to the source and the IDL, and the settings needed to rebuild the program.
A CLI, a Rust SDK and a Logos Core Module with a Basecamp UI read it.
They can also rebuild the source and check that it matches the code on chain.

![The store home: a ledger of facts, shelves of program cards, tag tiles](docs/screenshots/01-search.png)
![Entry page with a verified program](docs/screenshots/04-entry-verified.png)
![Entry page where the rebuild does not match the chain](docs/screenshots/07-entry-mismatch.png)

Every entry has one of six trust states. Each has its own shape, its own colour and its own words, so no state
depends on colour alone. The second image is the same marks in greyscale.

![The six trust marks at three sizes, in colour](docs/screenshots/trust-seals.png)
![The six trust marks in greyscale](docs/screenshots/trust-seals-grey.png)

More screens: [IDL available](docs/screenshots/02-entry-idl-available.png),
[IDL unavailable](docs/screenshots/03-entry-idl-unavailable.png),
[settings](docs/screenshots/05-settings.png), [about](docs/screenshots/06-about.png).
The design rules are in [modules/lez_registry_ui/DESIGN.md](modules/lez_registry_ui/DESIGN.md).
`scripts/ui-shots.sh` redraws all of these from a mocked core. The store UI in the real Basecamp 0.3.2 app, on a local
stack: [home](docs/screenshots/basecamp-home.png), [entry with an author icon](docs/screenshots/basecamp-card-detail.png),
[listing text and links](docs/screenshots/basecamp-listing.png), [table beside an entry](docs/screenshots/basecamp-table-entry.png),
[registrations](docs/screenshots/basecamp-registrations.png), [hostile text](docs/screenshots/basecamp-hostile-text.png),
[dead listing pointer](docs/screenshots/basecamp-dead-listing.png), [storage node down](docs/screenshots/basecamp-storage-down.png)
([home](docs/screenshots/basecamp-storage-down-home.png)). The earlier list UI there:
[list](docs/screenshots/basecamp-list.png), [entry](docs/screenshots/basecamp-entry-source-unavailable.png),
[third-party entry](docs/screenshots/basecamp-third-party.png), [error](docs/screenshots/basecamp-error.png).

## Quickstart

The demo runs the whole story on a local sequencer and a local Logos Storage node: deploy the registry, register
programs, update, search, verify by rebuilding, and read through the Core Module.

```sh
scripts/demo.sh
```

It needs Rust, Docker (running), `logosctl` with `storage_module`, 20 GB of free disk and free ports 3040 and 18211.
It takes about 15 minutes. It checks these prerequisites first. It stops everything it started when it ends.
Each step ends PASS, FAIL or SKIP. See [docs/demo.md](docs/demo.md) for the expected output and optional variables.

`scripts/demo.sh --testnet` is read only. Testnet 0.4 is not public yet, so it reports that and skips.

## Three surfaces

| Surface | What it is | Where |
| --- | --- | --- |
| CLI | `lez-registry`: register, update, show, list, search, verify, build, and more | `cli/` |
| SDK | Rust library `registry_sdk`. The CLI and the Core Module both call it | `sdk/`, guide: [docs/sdk.md](docs/sdk.md) |
| Core Module and UI | `lez_registry` (read-only, eleven methods) and `lez_registry_ui` for Basecamp | `modules/`, guide: [docs/integrate.md](docs/integrate.md) |

Build the CLI with `cargo build --release -p lez-registry`. The binary is `target/release/lez-registry`.
Build both modules with `scripts/build-lgx.sh` (needs nix). The `.lgx` files go to `dist/`.

## Register, resolve, verify

Register a program from a manifest. `examples/lez-registry.toml` is a sample. `--dry-run` sends nothing.

```sh
lez-registry apply --author <your account> --dry-run
lez-registry apply --author <your account>
```

Or give the fields directly: `lez-registry register --program <id> --author <account> --name <name> --version <v> --author-label <label> --description <text>`.
Change an entry you authored with `lez-registry update`. `lez-registry idl push` uploads an IDL to Logos Storage.
Add an icon, a description and links with `--listing`, see [docs/listing.md](docs/listing.md).

Resolve a program:

```sh
lez-registry show <program id>
lez-registry search --name counter --tag demo
lez-registry list
```

Check it. This rebuilds the source in the pinned builder container and compares the image ID with the live one.
The verdict is `Match`, `Mismatch`, `Stale`, `BuildFailed` or `SourceUnavailable`.

```sh
lez-registry verify <program id>
```

`Match` means the bytecode was built from this source with this builder. It does not mean the source is safe.

From a Logos app, call `resolveProgram` on the Core Module. [docs/integrate.md](docs/integrate.md) shows it in three
steps with a QML sample. [docs/sdk.md](docs/sdk.md) covers the Rust library. [docs/verify.md](docs/verify.md) shows how
to make your program verifiable. [modules/lez_registry/README.md](modules/lez_registry/README.md) lists the module methods.

## Layout

| Path | What is in it |
| --- | --- |
| `program/registry_core/` | The registry logic as plain Rust, with unit and property tests |
| `program/methods/guest/` | The risc0 guest that is deployed. Its own workspace and lockfile |
| `program/tests/` | Flow tests for the program |
| `sdk/` | `registry_sdk`: chain reads, writes, resolve, search, verify, local marks |
| `cli/` | The `lez-registry` command |
| `ffi/` | C ABI over the SDK, used by the Core Module |
| `modules/lez_registry/` | The Core Module (Rust library, `.lidl` contract, nix flake) |
| `modules/lez_registry_ui/` | The Basecamp UI module (QML) and its design notes |
| `idl/` | The registry's own IDL |
| `artifacts/` | The built guest binary and its image ID |
| `builder/` | Notes and a Dockerfile template for the reproducible build |
| `examples/` | A sample `lez-registry.toml` and a QML resolve sample |
| `e2e/` | End-to-end helpers and the `hello` fixture program |
| `bench/` | Cycle count benchmark ([docs/cycles.md](docs/cycles.md)) |
| `scripts/` | Local stack, build, deploy, demo and check scripts |
| `docs/` | Guides, design and decisions |

## Version pins

From `pins.conf`:

| Item | Value |
| --- | --- |
| LEZ | `v0.4.0-rc3` |
| risc0 | `3.0.5` |
| Rust toolchain | `1.98.1` |
| Builder image tag | `r0.1.91.1` |
| SPEL branch | `refactor/lez-v0.4.x` |
| Module builder | `0.3.3` |
| Storage module | `v3.0.2` |

## Network use and telemetry

The software sends no analytics, telemetry or crash reports. By default it contacts only your sequencer and your
storage node. Git, crates.io and the builder image registry are used only if you allow them. Each has an off
switch. CI runs `scripts/check-no-telemetry.sh`. Details: [docs/network-uses.md](docs/network-uses.md).

## Platforms

The two modules are built for Linux and macOS. Windows and Android are not built and are untested.
Rebuild verification needs a container runtime, so it is desktop only. Details: [docs/platforms.md](docs/platforms.md).

## Status and limits

- Testnet 0.4 is not public yet. Nothing is deployed there. See [DEPLOYMENTS.md](DEPLOYMENTS.md).
- The demo and all tests run against a local standalone sequencer only.
- The CI workflows in `.github/workflows/` have not been run on hosted runners.
- The `Mismatch` and `Stale` verdicts are covered by unit tests only. The end-to-end runs show `Match`,
  `BuildFailed` and `SourceUnavailable`, and an IDL hash mismatch.
- The UI draws all six trust states: match, mismatch, stale, build failed, source unavailable and not verified.
  The screenshots above come from an offscreen render against a mocked core. In Basecamp 0.3.2, on the local stack,
  four were seen with real verdict records: match, mismatch (a third-party entry), source unavailable and not
  verified, plus "match on file" from the local index. Stale and build failed were not seen in the app. The store UI
  (home, cards, Table, entry tabs, author icons drawn on a Canvas, listings) ran there on 2026-11-16 with the
  eleven-method Core Module. See [docs/integrate.md](docs/integrate.md#what-was-tested).
- Windows and Android modules are not built.
- A sequencer that lies about state is not defended against.
- Out of scope: a trust score or curation, a hosted indexer or verifier, and payments.

## Design

[docs/design.md](docs/design.md) explains the choices and the threat model. Every decision is in
[docs/decisions.md](docs/decisions.md) (ADR-01 to ADR-28).

## Licence

Dual licensed under MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE). The Rust crates declare `license = "MIT OR Apache-2.0"`.
The UI module bundles the Cormorant Garamond font under the SIL Open Font License
(`modules/lez_registry_ui/qml/assets/fonts/OFL.txt`).
