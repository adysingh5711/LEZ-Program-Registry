# lez_registry (Core Module)

Read-only Basecamp core module over `registry_sdk`. The contract is
[`lez_registry.lidl`](lez_registry.lidl): ten methods, each `(args: tstr) -> tstr`.
The argument is one JSON object as text. The reply is JSON text, or text that starts with `error: `.
The module writes nothing to the chain.

| Method | Arguments | Reply |
|---|---|---|
| `resolveProgram` | `{"program": "<base58 id>"}` | `registered`, `entry`, `kind`, `freshness`, `third_party_count`, `header_immutable`, `idl`, `source`, `label` |
| `getIdl` | `{"program": "<base58 id>"}` | `{"idl": {"status", ...}, "source"}` |
| `listEntries` | `{}` or `{"full": true}` | `{"source", "count", "entries": [...]}` |
| `searchEntries` | `{"name"?, "author"?, "tag"?}` (at least one) | same shape as `listEntries` |
| `entriesByAuthor` | `{"author": "<base58 id>"}` | `{"count", "entries": [...]}` |
| `thirdPartyEntries` | `{"program": "<base58 id>"}` | `{"count", "entries": [...]}` |
| `localMark` | `{"program": "<base58 id>"}` | `{"mark": null}` or `{"mark": {"image_id", "commit", "builder", "at_ms"}}` |
| `setLocalMark` | `{"program": "<base58 id>"}` | `{"mark": {...}}` |
| `getConfig` | `{}` | `{"config": {...}, "config_path"}` |
| `setConfig` | any subset of the config keys | `{"config": {...}, "config_path"}` |

`resolveProgram` carries a ready label (ADR-24):
`"label": {"text": "counter 1.0.0 by alice | deployer | fresh | not verified on this machine", "kind": "deployer", "freshness": "fresh", "verified": false}`.
`verified` is true only for a fresh entry with a local verify mark on this machine. Facts only, no score.

`setLocalMark` writes a mark without running a verify. Call it only after a verify run returned `Match`.

## Examples

```
resolveProgram    {"program": "11111111111111111111111111111111"}
getIdl            {"program": "11111111111111111111111111111111"}
listEntries       {"full": false}
searchEntries     {"name": "counter", "tag": "demo"}
entriesByAuthor   {"author": "11111111111111111111111111111111"}
thirdPartyEntries {"program": "11111111111111111111111111111111"}
localMark         {"program": "11111111111111111111111111111111"}
setLocalMark      {"program": "11111111111111111111111111111111"}
getConfig         {}
setConfig         {"sequencer_url": "http://127.0.0.1:3040"}
```

From the command line: `logoscore call lez_registry resolveProgram '{"program":"<id>"}'`.

From QML (the UI module goes only through this call):

```qml
logos.callModuleAsync("lez_registry", method, [JSON.stringify(args)], done)
```

## Checks

```
nix build .#lgx
../../scripts/check-core-lgx.sh result*/*.lgx   # symbols, dlopen, dispatch getConfig
tests/load.sh result*/*.lgx                     # install and call in a logoscore daemon
```
