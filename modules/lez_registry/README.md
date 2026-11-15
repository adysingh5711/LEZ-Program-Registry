# lez_registry (Core Module)

Read-only Basecamp core module over `registry_sdk`. The contract is
[`lez_registry.lidl`](lez_registry.lidl): eleven methods, each `(args: tstr) -> tstr`.
The argument is one JSON object as text. The reply is JSON text, or text that starts with `error: `.
The module writes nothing to the chain.

| Method | Arguments | Reply |
|---|---|---|
| `resolveProgram` | `{"program": "<base58 id>"}` | `registered`, `entry`, `kind`, `freshness`, `third_party_count`, `header_immutable`, `idl`, `source`, `label`, `local_result` |
| `getIdl` | `{"program": "<base58 id>"}` | `{"idl": {"status", ...}, "source"}` |
| `listEntries` | `{}` or `{"full": true}` | `{"source", "count", "entries": [...]}`; each entry has `no_program` and `verdict` (see below) |
| `searchEntries` | `{"name"?, "author"?, "tag"?}` (at least one) | same shape as `listEntries` |
| `entriesByAuthor` | `{"author": "<base58 id>"}` | `{"count", "entries": [...]}` |
| `thirdPartyEntries` | `{"program": "<base58 id>"}` | `{"count", "entries": [...]}` |
| `localMark` | `{"program": "<base58 id>", "author"?: "<base58 id>"}` | `{"mark", "verdict", "result"}` (see below) |
| `setLocalMark` | `{"program": "<base58 id>"}` | `{"mark": {...}}` |
| `getConfig` | `{}` | `{"config": {...}, "config_path"}` |
| `setConfig` | any subset of the config keys | `{"config": {...}, "config_path"}` |
| `getListing` | `{"cid": "<listing cid>", "sha256": "<64 hex>", "size"?: 32, 64 or 128}` | `{"listing": {...}}` (see below). No chain read |

`resolveProgram` carries a ready label (ADR-24):
`"label": {"text": "counter 1.0.0 by alice | deployer | fresh | not verified on this machine", "kind": "deployer", "freshness": "fresh", "verified": false, "verdict": "unverified"}`.
`label.verdict` is one of six names: `match`, `mismatch`, `stale`, `build-failed`, `source-unavailable`, `unverified`.
`verified` is true only when `verdict` is `match`. Facts only, no score. A verdict is a fact about this machine.
A client that finds no `label.verdict` uses `label.verified`. A name it does not know is `unverified`.

`resolveProgram` also returns `local_result`: the record of the last local `verify` run for the entry, or `null`
(always `null` for `stale` and `unverified`). The object has nine keys: `verdict`, `at_ms`, `image_id`, `commit`,
`builder`, `rebuilt_image_id`, `elf`, `reason`, `reason_text`. A key that does not apply is `null`.

`localMark` reply: `{"mark": ..., "verdict": "<name>", "result": {...} | null}`. `mark` is
`{"image_id", "commit", "builder", "at_ms"}` for a current match and `null` in every other case. `result` is the
same object as `local_result`. Without `author` it reads the deployer entry like `resolveProgram`. With `author`
it reads the third-party entry by that author, live (no cache). No such entry gives
`{"mark": null, "verdict": "unverified", "result": null}`.

Each row of `listEntries` and `searchEntries` carries `verdict`, one of the same six names. The core reads again
each row that has a verify result on file (2 chain reads per row) and checks the result against the live entry and
loader header. A row with no result is `unverified`. With `source` as `{"cache_age_secs": N}` no check ran. The key is
missing when `verified.json` cannot be read or the core is older: draw no trust mark then. A row of an entry with no
result keeps the name and version of its first read until `listEntries` runs with `{"full": true}`.
Rules and table: [docs/integrate.md](../../docs/integrate.md#list-rows).

Every entry (rows, `resolveProgram`, `entriesByAuthor`, `thirdPartyEntries`) carries `listing_cid` and
`listing_sha256` (hex): the pointer to the author's listing, both empty strings when the entry has none.
`icon_cached` is `true` when the icon of that listing is already in the local cache, so `getListing` will answer it
without asking storage. A list call never fetches a listing and never carries pixels.

`getListing` takes the pointer from a row and fetches the manifest from storage, hash-checked. Reply:

```json
{"listing": {
  "status": "available", "reason": null,
  "icon": {"w": 128, "h": 128, "rgba": "<base64 of w*h*4 bytes: 8-bit RGBA, straight alpha, row by row>"},
  "icon_status": "ok", "icon_reason": null,
  "description": "...", "links": [{"label": "Docs", "url": "https://example.org/docs", "host": "example.org"}],
  "screenshots": [{"cid": "...", "sha256": "...", "caption": "..."}],
  "cached": false}}
```

- `status` is `none` (empty `cid`, no I/O), `available`, or a failure: `not-found`, `hash-mismatch`, `too-large`,
  `invalid`, `storage-unavailable`. A failure has a fixed `reason` sentence and no other listing data.
- The icon has its own status: `icon_status` is `ok`, `none` (the listing names no icon) or the same failure words,
  with a fixed `icon_reason`. An icon failure keeps `description` and `links`. Unknown words mean no icon.
- `icon` is decoded pixels, not a URL: the host sandbox of Basecamp blocks `file:`, `data:` and `image:` sources for
  a UI module, so draw them on a `Canvas` (`drawImage` of image data). The core re-encodes and decodes the PNG itself.
  `size` (default 128) is the largest side: a larger icon is scaled down by a fixed box filter, a smaller one is never
  scaled up. A reply is up to about 88 KB for one 128 px icon (22 KB at 64, 6 KB at 32). Ask for one icon at a time.
- `cached` is `true` when the icon file was already in the local cache before this call.
- `screenshots` is metadata only. Nothing draws them yet.
- Storage is asked at most twice for one `cid` in a session. After two failures the same failure answer comes back with
  no storage call, until `setConfig` runs. One fetch runs at a time. Limits are 5 s for the manifest and 5 s for the icon.
- A bad `size` or `sha256` is an `error: ...` reply. Older clients ignore the new row keys.

`setLocalMark` writes a match without running a verify. Call it only after a verify run returned `Match`.
Details: [docs/integrate.md](../../docs/integrate.md#local-verdict).

## Examples

```
resolveProgram    {"program": "11111111111111111111111111111111"}
getIdl            {"program": "11111111111111111111111111111111"}
listEntries       {"full": false}
searchEntries     {"name": "counter", "tag": "demo"}
entriesByAuthor   {"author": "11111111111111111111111111111111"}
thirdPartyEntries {"program": "11111111111111111111111111111111"}
localMark         {"program": "11111111111111111111111111111111"}
localMark         {"program": "11111111111111111111111111111111", "author": "11111111111111111111111111111111"}
setLocalMark      {"program": "11111111111111111111111111111111"}
getConfig         {}
getListing        {"cid": "<listing cid>", "sha256": "<64 hex>", "size": 64}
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
