# Resolve a program from your Logos app

Use this page if your app or module needs to answer one question: what does the registry say about this program ID?
There are two ways in:

- A QML or Basecamp module calls the Core Module `lez_registry`. This page covers it in three steps.
- A Rust or C program uses the SDK or the C ABI. See [Rust and C](#rust-and-c).

The registry is read-only from here. Nothing on this page writes to the chain.

## Three steps

### 1. Depend on the Core Module

Add `lez_registry` to `dependencies` in your module's `metadata.json`:

```json
"dependencies": ["lez_registry"]
```

`modules/lez_registry_ui/metadata.json` does the same. The Core Module lists `storage_module` as its own dependency
(`modules/lez_registry/metadata.json`). It reads IDL files through it. Basecamp 0.3.2 ships `storage_module` in the app
and loads it at start, so installing `lez_registry` from a local `.lgx` needs nothing more.

### 2. Call `resolveProgram`

The contract is `modules/lez_registry/lez_registry.lidl`. Every method is `(args: tstr) -> tstr`.
The argument is one JSON object, as text. The reply is JSON text, or text that starts with `error: `.

From QML, the argument list holds one string:

```qml
logos.callModuleAsync("lez_registry", "resolveProgram", [JSON.stringify({ program: id })], function (raw) { /* ... */ })
```

`logos.callModule("lez_registry", "resolveProgram", [JSON.stringify({ program: id })])` is the blocking form. Prefer the
async one, because a call can wait on the network. `logos` is injected by the host. It does not exist in a plain `qml`
run, so check `typeof logos` as the sample does.

`program` is the base58 text of the 32-byte program ID. A bad ID gives `error: ...` text, not a crash.

The reply can arrive as JSON text, and the bridge may encode it twice. Decode it until it is an object. A string that
starts with `error:` is a failure and must not be parsed. `Resolve.qml` has a short `decode` function for this.

From a shell: `logoscore call lez_registry resolveProgram '{"program":"<id>"}'`.

### 3. Show the reply

The sample is [`examples/qml-resolve/Resolve.qml`](../examples/qml-resolve/Resolve.qml). Set its `program` property.
It shows the name and version, the kind, the freshness, whether it is verified on this machine, and "IDL unavailable (reason)".

A complete, buildable module is in [`examples/integration-module`](../examples/integration-module): `metadata.json`,
`flake.nix`, and a `qml/Main.qml` with a text field that feeds `Resolve.qml`. Copy it as a starting point. Keep
`Resolve.qml` inside `qml/`, because the module builder copies that directory and not only the entry file. A `ui_qml`
module also needs a 256x256 PNG icon named in `metadata.json`.

If a coding agent does the integration for you, point it at [`skills/lez-registry/SKILL.md`](../skills/lez-registry/SKILL.md).
It holds the same three steps, the reply shape and how to show "IDL unavailable".

## The reply

Field values below are made up. The field names come from `resolved_json` and `entry_json` in `ffi/src/lib.rs`.

```json
{
  "registered": true,
  "entry": {
    "kind": "deployer",
    "program": "<base58 program id>",
    "author": "<base58 author id>",
    "name": "counter",
    "version": "1.0.0",
    "author_label": "alice",
    "description": "Counts things.",
    "tags": ["demo"],
    "image_id": "<64 hex characters>",
    "idl_cid": "<storage CID>",
    "idl_sha256": "<64 hex characters>",
    "source_url": "https://example.org/counter",
    "source_commit": "0123456789abcdef0123456789abcdef01234567",
    "source_cid": null,
    "source_sha256": null,
    "build": { "builder": "<builder image>", "manifest_path": "program/Cargo.toml", "bin": "counter", "features": "", "locked": true },
    "registered_at_ms": 1760000000000,
    "updated_at_ms": 1761000000000,
    "revision": 3,
    "seq": 4
  },
  "kind": "deployer",
  "freshness": "fresh",
  "third_party_count": 0,
  "header_immutable": false,
  "unsupported_layout": null,
  "idl": { "status": "available", "idl": { "name": "counter", "instructions": [] } },
  "source": "live",
  "label": {
    "text": "counter 1.0.0 by alice | deployer | fresh | not verified on this machine",
    "kind": "deployer",
    "freshness": "fresh",
    "verified": false,
    "verdict": "unverified"
  },
  "local_result": null
}
```

| Field | Meaning |
|---|---|
| `registered` | `true` if there is a deployer entry. |
| `entry` | The entry, or `null`. |
| `kind` | `deployer` or `third-party`. `null` if there is no entry. |
| `freshness` | `fresh`, `stale`, `no-program` or `unknown`. See below. |
| `third_party_count` | How many third-party entries are about this program. Fetch them with `thirdPartyEntries`. |
| `header_immutable` | The loader header of the program is immutable. |
| `unsupported_layout` | `null`, or a number: the registry holds a newer record layout than this module reads. `entry` is `null` then. |
| `idl` | The IDL status. See below. |
| `source` | `"live"`, or `{ "cache_age_secs": N }` if the answer came from the local index. |
| `label` | One line of facts, and `verdict`, one of six names (see [Local verdict](#local-verdict)). `verified` is `true` only when `verdict` is `match`. |
| `local_result` | The record of the last local `verify` run for this entry, or `null`. See [Local verdict](#local-verdict). |

### Local verdict

`label.verdict` tells what `lez-registry verify` found on this machine. The Core Module reads it from
`verified.json` and the live loader header. Do not compute it again in your app. It is one of six names:

| `label.verdict` | `label.verified` | `local_result` | Meaning |
|---|---|---|---|
| `match` | `true` | object | The last rebuild gave the entry's image id. |
| `mismatch` | `false` | object (`reason` is `image-id-differs` or `elf-differs`) | The last rebuild gave another image id, or other deployed bytes. |
| `stale` | `false` | `null` | The loader header no longer holds the entry's image id. `freshness` is `stale` too. |
| `build-failed` | `false` | object (`reason` is `null`) | The last rebuild did not finish. Nothing is concluded about the program. |
| `source-unavailable` | `false` | object (`rebuilt_image_id` is `null`) | The source could not be fetched. Nothing is concluded about the program. |
| `unverified` | `false` | `null` | No result on this machine, or an old one that no longer counts. |

`label.text` ends with a matching phrase: `verified on this machine`, `rebuild did not match on this machine`,
`rebuild failed on this machine`, `source not available on this machine`, or `not verified on this machine`
(for `stale` and `unverified`).

A non-null `local_result` has the same `verdict` as the label. It always has these nine keys, and a key that
does not apply is `null`:

| Key | Value |
|---|---|
| `verdict` | `match`, `mismatch`, `build-failed` or `source-unavailable` |
| `at_ms` | Local time of the run, in milliseconds |
| `image_id` | 64 hex characters: the entry's image id at the time of the run |
| `commit` | The entry's `source_commit` at the time of the run (chain text) |
| `builder` | The entry's builder at the time of the run (chain text) |
| `rebuilt_image_id` | 64 hex characters, set when the rebuild finished |
| `elf` | `true` if the run also compared the deployed bytes |
| `reason` | A code (see [verify.md](verify.md#reason-codes)), or `null` |
| `reason_text` | A fixed sentence from the module for that code, or `null` |

Rules for your app:

- A local verdict is a fact about this machine, not about the program and not about the chain. Do not present it as a
  property of the program. Say "on this machine".
- Show a failure as a failure. Never show `mismatch`, `build-failed` or `source-unavailable` as verified, and never
  hide it as "not verified".
- If `label.verdict` is missing, the core is older. Use `label.verdict = label.verified ? "match" : "unverified"`.
- If `label.verdict` holds a name your app does not know, show `unverified`. Never map an unknown value to `match`.
- Show the run time (`at_ms`) next to a result. A result has no expiry by age.
- A cache answer (`source` is `{ "cache_age_secs": N }`) gives the state as of the local index. Show the age.

`localMark` returns the same facts for one program. Its request is `{"program": "<base58>"}`, plus an optional
`"author": "<base58>"` to read the third-party entry by that author. Its reply is:

```json
{ "mark": null, "verdict": "mismatch", "result": { "verdict": "mismatch", "at_ms": 1763200300000, "image_id": "...",
  "commit": "...", "builder": "...", "rebuilt_image_id": "...", "elf": false,
  "reason": "image-id-differs", "reason_text": "The rebuilt image ID differs from the one on chain." } }
```

- `mark` keeps its old meaning. It is `{ "image_id", "commit", "builder", "at_ms" }` for a current match, and `null` in
  every other case.
- `verdict` is one of the six names. `result` is the `local_result` object, or `null`.
- With `author`, the module reads that third-party entry and the loader header live. There is no cache fallback. If
  there is no such entry, the reply is `{"mark": null, "verdict": "unverified", "result": null}`.

`setLocalMark` is unchanged. It writes a `match` for the program on the word of the caller, with no rebuild.
Call it only after a verify run returned `Match`.

### List rows

Each row of `listEntries` and `searchEntries` has all the entry fields, `no_program`, and one more key: `verdict`.
It is one of the six names of [Local verdict](#local-verdict). A row has no `local_result`. Call `localMark` or
`resolveProgram` for the details of one entry.

| Row `verdict` | When |
|---|---|
| `match`, `mismatch`, `build-failed`, `source-unavailable` | A result for this entry is on file on this machine, it still counts, and the loader header still holds the entry's image id. |
| `stale` | A result is on file, but the loader header now holds another image id. |
| `unverified` | No result on file, or one that no longer counts, or the program has no loader header. |
| key missing | The core could not read `verified.json`, or the core is older. |

Rules for your app:

- A missing `verdict` key means no trust mark in the row, and no "Verified here" filter. Do not guess a value.
- A name you do not know is `unverified`. Never default to `match`. Do not call `localMark` once for each row.
- With `source: { "cache_age_secs": N }` no check ran. Each verdict is as of the local index. Show the age.
- When `resolveProgram` gives a verdict for the entry the user opened, that verdict wins over the row.
- "Verified here" is the rows with `verdict` equal to `match`. Filter in your app, with no call. For a cache answer, call it
  "Matched on file".
- Open product choice: in the store UI the "Verified here" chip tests the verdict of each entry on its own. The shelf tests
  the entry that is the face of the card. We have not decided which rule is better.

Limits:

- A row with no result on file is shown as the index first read it. If the author updated that entry later, the row
  still holds the old name and version until `listEntries` or `searchEntries` runs with `{"full": true}`. A row with a result on file is
  read again on every live call, so its name, version and image id are current.
- Cost: 2 chain reads (the entry and the loader header) for each row that has a result on file. Rows with none cost
  nothing. A `full: true` call reads every row anyway, so it adds no second read.
- If one of those reads fails, the call is an `error: ...` reply, and the next call falls back to the cache.

### Listing and icon

An entry can name a listing: a description, links and an icon that the author published on Logos Storage. Every entry
in a reply has `listing_cid` and `listing_sha256` (both `""` when it has none) and `icon_cached` (the icon is already
on this machine). A list call never fetches a listing. To show one, call `getListing` with the pointer from the row:

```
getListing  {"cid": "<listing_cid>", "sha256": "<listing_sha256>", "size": 64}
```

The reply holds `status`, `reason`, `description`, `links`, `screenshots`, `cached`, and `icon` with `icon_status` and
`icon_reason`. `status` is `available` or a fixed failure word (`not-found`, `hash-mismatch`, `too-large`, `invalid`,
`storage-unavailable`), or `none` for an empty `cid`. The icon fails on its own: the text stays and `icon` is `null`.

Rules for your app:

- `icon` is `{"w", "h", "rgba"}`: base64 of 8-bit RGBA pixels, straight alpha. It is not a URL. The Basecamp host blocks
  file, data and image sources for a UI module, so draw the pixels on a `Canvas`. Decode the base64 in JS yourself
  (`Qt.atob` corrupts binary there) and use `drawImage` of image data (`putImageData` draws nothing).
- `size` is 32, 64 or 128 (default 128). The core scales down and never up. One icon is up to about 88 KB of base64.
- Ask for one listing at a time, only for what is on screen, and keep each answer for the session. After two failures
  for one pointer the core answers from memory with no storage call.
- Draw the program mark for `none`, any failure and any word you do not know. Show `reason` as plain text.
- An author icon never changes a trust state. Text and links are untrusted: plain text, and a link opens only on a click.
- An older core has no `getListing` and no `listing_cid` key. Draw program marks and ask nothing.

### Freshness

| Value | What it means | What `Resolve.qml` shows |
|---|---|---|
| `fresh` | The loader header's image ID equals the entry's. | "Current, read live", or "Current, local index N s old" if `source` is a cache object. |
| `stale` | The program was changed after the entry was written. | "Stale: ..." |
| `no-program` | There is no loader header at that account. | "Not a program" |
| `unknown` | A header exists, but there is no entry to compare. | "Freshness unknown" |

Show the freshness next to the name. Do not show a fresh and a stale entry the same way.
A cache answer can be old. Show its age.

### IDL status

`idl.status` is one of `available`, `unresolvable`, `hash-mismatch`, `parse-error` or `not-configured`.
Only `available` has an `idl` value. The other four have a `reason` text.

An IDL can be missing while everything else is fine. Show the name, version, kind and freshness anyway, then add
"IDL unavailable (reason)". It is not a trust failure. On `hash-mismatch` the content is not what the entry's SHA-256
names, so the Core Module does not return it.

### A program that is not registered

`resolveProgram` does not fail for it. You get `registered: false`, `entry: null`, `kind: null`. Show "Not registered".
`freshness` still tells you whether the account holds a program (`no-program` if it does not).
Do not treat "not registered" as "not safe", or the reverse. It only means no one registered it here.

### Errors

An `error: ...` string means the call failed. Examples: a bad program ID, or a sequencer that cannot be reached with no
local index to fall back on. Show the text as it is, and let the user retry.

## Untrusted text

`name`, `version`, `author_label`, `description`, `tags`, `source_url`, `label.text`, every `reason` and
`local_result.commit` and `local_result.builder` come from the chain or from a file the chain points to.
Anyone can register a program. Treat all of it as hostile input.
`local_result.reason_text` is different: it is a fixed sentence from the module, not chain text. Set it to plain text too.

- QML `Text` defaults to `Text.AutoText`, which turns HTML-like text into rich text. Set `textFormat: Text.PlainText` on every
  `Text` that shows registry data. The sample does, and `check.qml` fails if a visible `Text` is not plain.
- Do not make `source_url` a link without showing the user the URL first.
- Do not put registry text into HTML, a shell command or a file path.
- Set a width and a wrap mode. A name can be long and have no spaces.

## Rust and C

For a Rust app, use `registry_sdk` directly. See [`docs/sdk.md`](sdk.md): `resolve_or_cache` returns the same facts as
`resolveProgram`.

For C or any language with a C FFI, `ffi/registry_ffi.h` has two functions:

```c
char *lpr_call(const char *method, const char *json);  /* reply is JSON, or "error: ..." */
void  lpr_free(char *s);                               /* release what lpr_call returned */
```

The method names and the JSON are the same as in the Core Module. `json` may be `NULL`, which means `{}`.
The library is the `cdylib` or `staticlib` of the `registry_ffi` crate. One difference: the C ABI reads IDL files
through `logosctl`, and the Core Module reads them through `storage_module`.

## What was tested

Tested:

- `Resolve.qml` loads in Qt 6.9.2 (offscreen, `qml` from the pinned nixpkgs) against a mocked core. `scripts/ui-shots.sh` runs
  `examples/qml-resolve/check.qml`, which loads five states: fresh with a local mark, a cache answer with an IDL
  hash mismatch, stale with an unresolvable IDL, not registered, and an `error:` reply. It checks the visible text
  of each and that every visible `Text` is `PlainText`. It also covers a JSON reply that is encoded twice.
- The method names, argument keys and reply fields on this page were read from `modules/lez_registry/lez_registry.lidl`
  and `ffi/src/lib.rs`. The unit tests in `ffi/src/lib.rs` cover `resolveProgram` on an in-memory chain.
  One of them drives all six `label.verdict` states through `resolveProgram` and `localMark`, including `localMark`
  with `author`, and checks the nine keys of `local_result`.
- `examples/integration-module`: `nix build .#lgx` and `.#lgx-portable` succeed, and `scripts/check-lgx-manifest.py` passes on the
  portable bundle, which contains `Main.qml` and `Resolve.qml`. `examples/integration-module/check.qml` (run by
  `scripts/ui-shots.sh`) types an ID into `Main.qml` and checks the mocked answer on screen.
- `qmllint` 6.9.2 on both QML files reports only style notes. `Resolve.qml` has one: it calls `mock` as a `var` property.
- Basecamp 0.3.2 (the macOS release app), on the local stack, with the `lez_registry` and `lez_registry_ui` builds
  of 2026-11-15. Both portable `.lgx` files installed through Package Manager, Install Local Package: `lez_registry`
  first, then `lez_registry_ui`, and later a reinstall of the UI. The app ran in its own `--user-dir` and `HOME`,
  with its own storage node. Seen in the app:
  - Settings: the fresh form, unsaved changes, and "Saved". The config file had the values afterwards.
  - The list read live from the chain, with the trust column. Rows showed four verdicts read from a real
    `verified.json` (written by `lez-registry verify`): "Verified match", "Does not match" (a third-party entry),
    "Source unavailable" and "Not verified". "Verified here" was offered and filtered to the match. "Deployer
    only", "Has IDL", Clear, and a search by name and by tag worked.
  - Entry pages for a match, a recorded failure (source unavailable, with its reason) and a not-verified entry.
    "IDL available" with the IDL text read through the app's own `storage_module`. "IDL unavailable" for a CID that
    no node holds and for a hash mismatch, with the metadata still shown.
  - A third-party entry opened from "Other descriptions" showed its own verdict ("Does not match"), not the
    deployer's ("Source unavailable").
  - An entry whose name, description, author label and tag hold HTML tags showed them as plain text.
  - With the storage node stopped, the entry kept its metadata and said "IDL unavailable" with the reason.
  - A wrong sequencer URL: the list fell back to the local index ("Not live", verdicts "on file"), a failed
    Refresh kept the rows and said so, and with no index the error panel said "Cannot reach the sequencer".
  - Refresh from the chain, and window sizes from 800 px (the app's minimum) to 1472 px: the single pane with
    "Back to list" and the split list and entry.
  - Three defects found there are fixed: the list did not reload after Settings were saved, an entry opened at the
    old scroll offset, and a filter chip that turned on moved the next chip. The IDL chip is now "Has IDL",
    because rows carry the CID and not whether the file can be fetched.
  To make the app's storage node reach a local storage node, put a `bootstrap-node` entry (the local node's SPR) in
  `$HOME/.logos_storage/config.json` before you start Basecamp.
- Basecamp 0.3.2 again on 2026-11-16, with the store UI and the eleven-method Core Module (`getListing`, rows with
  `listing_cid` and `icon_cached`). Both portable `.lgx` were built fresh and installed with Install Local Package, core
  first. `tests/load.sh` passed on the dev `.lgx` first. The local stack held 10 programs and 13 entries: the registry
  with a 128 x 128 icon, a token with an icon, text and two links, a text-only listing, a dead listing pointer, an
  untagged entry, an entry with markup, reordering characters and long words, two third-party entries (one with its
  own icon), a program with only a third-party entry, and an IDL hash that does not match. Seen in the app:
  - The home: the ledger strip, the shelves, the tag tiles, and a tag tile opening its shelf. "See all" was shown but
    not clicked, and the filter chips were not used in this run.
  - Author icons drawn on the Canvas from `getListing` pixels on cards (48 px), on the entry (from 128 px) and on a
    third-party row (40 px, a 64 px icon). Cards without a listing draw the program mark. The `.js` imports load under
    the plugin sandbox. No QML error or "Blocked URL" line in the app log.
  - Search results as cards and as a table, "Name A to Z", a card to its entry and back, Back to list.
  - The five tabs: Overview with the listing text and links (shown as text, a copy icon each, never opened),
    Interface (the IDL read through the app's storage node), Source and build, Versions, Registrations with each
    entry's own verdict. The facts column beside the entry at 1472 px and under it at 800 px. A copy icon put the
    link in the clipboard.
  - The dead listing pointer: "The listing file is not available from storage now." The rest of the entry is intact.
  - Markup and long words as plain text. Reordering characters had effect before the fix below, and none after it.
  - The verdicts match, source unavailable, mismatch (a third-party entry) and not verified. A wrong sequencer URL
    gave "Not live" with "Match on file", and a failed Refresh kept the rows and said so.
  - The storage node stopped and the listing cache cleared: the cards draw the program mark, the entry gives the
    fixed listing sentence and "IDL unavailable", and the verdict stays.
  - Keyboard: "/", Esc (query, third-party entry, entry), Tab across cards with the page scrolling, Right on the tabs.
  - Window sizes 800, 1472 and 1512 px.
  Five defects found there are fixed (`fix(ui): defects seen in Basecamp 0.3.2`): a tab picked below the fold threw
  the page back to the top; reordering characters in an author label, a description or a tag reordered the text; Esc
  did nothing on an entry opened from a card; switching apps drew a focus ring; Settings kept the form it read at start.
  The fixed UI was reinstalled. Four of the fixes were seen in the app after that. The focus ring fix was not (see below).

Not tested:

- Stale and build failed in Basecamp. The other four verdicts were seen there. The Core Module read the
  `verified.json` in its own config folder (`$XDG_CONFIG_HOME/lez-registry/`), copied there from the CLI run.
- The compact layout (panel under 560 px) in Basecamp: the app window does not go below 800 px.
- The whole keyboard map inside Basecamp. "/", Esc, Tab and Right on the tabs were used there. The rest of the order
  and the other keys were checked only offscreen (`scripts/ui-keys.qml`).
- The "Cannot reach the sequencer" panel with the store UI. With a wrong URL the app kept its local index, so the
  panel did not show. The panel for a missing sequencer URL was seen.
- The app-switch focus ring fix was checked by reading the code and in the offscreen run only. Switching apps for
  the check would have taken the focus from the user's own windows.
- An entry without an IDL: the CLI refuses `register` without one, so every entry in the run names an IDL.
- The mocked core in `check.qml` has not been given the new `label.verdict` and `local_result` fields.
- `Resolve.qml` does not show `label.verdict` yet. It still reads `label.verified` and shows a line only for a match, so a failure
  shows no line at all. Follow the rules in [Local verdict](#local-verdict) in your own app.
- `examples/integration-module` against a running stack and the real `lez_registry` module in Basecamp or `logoscore`.
- `Resolve.qml` against the real `lez_registry` module, in Basecamp or `logoscore`. The mock is written from the Rust
  code, so a mismatch with the real bridge would not show up. `lez_registry_ui` uses the same `logos.callModule`
  funnel, and it works against the real module in Basecamp 0.3.2 (see above).
- The C snippet. `ffi/tests/dlopen_check.c` is the repo's C check.
