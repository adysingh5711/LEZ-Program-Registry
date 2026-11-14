# Network uses

The registry software sends no analytics, telemetry or crash reports. It contains no tracking code, and CI
(`scripts/check-no-telemetry.sh`, job `telemetry`) fails on a telemetry crate or an analytics host.

## Always, on your own infrastructure

- Your sequencer: the node you point the configuration at. Reads and transactions go only there.
- Your storage node: IDL files and source archives are uploaded to and fetched from the node you configure.

Nothing else is contacted by default.

## Optional uses, each with an off switch

Each one prints `network: contacting <host> for <reason> (disable with <switch>)` before the call. Each is
off unless you allow it for that run or in your configuration.

| Use | What is contacted | Switch |
|---|---|---|
| Git forge | Clones the source repository to rebuild and verify a program | `--no-git` |
| crates.io | Downloads Rust dependencies during a verification build | `--offline` |
| Builder image registry | Pulls the pinned builder container image | `--builder-local <tar>` |

`--offline` turns all three off at once. The same list is printed by `lez-registry about` and shown on the
About page of the UI (`DISCLOSURES` in `sdk/src/disclosure.rs`).

## Dependency note

`opentelemetry-otlp` appears in `Cargo.lock` as a transitive dependency of the pinned LEZ wallet
(`logos-blockchain-tracing`). Our crates never name or start it, and the guard fails if one of them does.
