# Demo script

`scripts/demo.sh` runs the whole registry story on a real local standalone sequencer and a real Logos Storage node.
It needs Rust, Docker (running), `logosctl` with storage_module, 20 GB free disk and free ports 3040 and 18211.
Run it from a fresh clone with no edits; it takes about 15 minutes (measured: 14m18s). It checks the prerequisites
first (exit 2 with install hints when one is missing), builds what is missing, runs `lez-registry doctor` after the
registry deploy, and stops everything it started on exit. Exit 1 means a step failed.

Optional environment, never required:

- `LEZ`: a clone of logos-execution-zone at the pinned tag. Default: the shared clone if present, else cloned into `.lez/src`.
- `LOGOSCTL`: path to a `logosctl` that bundles storage_module.
- `E2E_MODULE_LGX`: a dev-variant Core Module `.lgx`. Without it the Core Module step builds with nix; with neither it reports SKIP.

`scripts/demo.sh --testnet` is read only (resolve, list, search, verify). Testnet 0.4 is not public yet (D-3), so it
prints that the registry is not deployed and marks the steps SKIP (exit 0).

Each header names the LP-0023 requirements it proves (ADR-23) and ends PASS, FAIL or SKIP. Expected end of a run:

```text
== summary
RESULT REQ        STEP
PASS  26         preconditions
PASS  26,3       start the stack from a stopped state (sequencer, storage node)
PASS  17         build the CLI
PASS  1,39       deploy the registry through the program loader
PASS  26         deploy the fixture program F
PASS  1,10,12,25 registry registers itself: IDL on Logos Storage and a source archive
PASS  2,4,5,12   deployer entry for F, signed by its deployer
PASS  4,5        a second account registers a third-party entry about F
PASS  16,10,18,24 Core Module: getIdl through storage_module inside logoscore
PASS  8,17       update by the fixture's author gives revision 1
PASS  8,5        the second account cannot update F's deployer entry (NotAuthor)
PASS  11,17      discovery: list and search
PASS  7,5        unauthorised deployer entry is rejected
PASS  6,13,17    verify: the registry rebuilds to Match
PASS  1,25       state decodes with stock SPEL
PASS  18         IDL unavailable keeps the metadata visible: missing CID, wrong hash, storage node down
DEMO: PASS
```

The unauthorised deployer entry (step 13) prints, in order: `refused: this program already has a registered entry`
(CLI), `refused: you do not control this program` (wallet simulation), then a forced send that the chain does not
apply (exit 3, effect `not applied`). F's entry is unchanged after each.
