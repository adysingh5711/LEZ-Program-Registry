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
It shows the name and version, the kind, the freshness, the local mark, and "IDL unavailable (reason)".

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
    "verified": false
  }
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
| `label` | One line of facts. `verified` is `true` only for a fresh entry with a local verify mark on this machine. |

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

`name`, `version`, `author_label`, `description`, `tags`, `source_url`, `label.text` and every `reason` come from the chain
or from a file the chain points to. Anyone can register a program. Treat all of it as hostile input.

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
- `examples/integration-module`: `nix build .#lgx` and `.#lgx-portable` succeed, and `scripts/check-lgx-manifest.py` passes on the
  portable bundle, which contains `Main.qml` and `Resolve.qml`. `examples/integration-module/check.qml` (run by
  `scripts/ui-shots.sh`) types an ID into `Main.qml` and checks the mocked answer on screen.
- `qmllint` 6.9.2 on both QML files reports only style notes. `Resolve.qml` has one: it calls `mock` as a `var` property.
- Basecamp 0.3.2 (the macOS release app), on the local stack. Both portable `.lgx` files installed through
  Package Manager, Install Local Package: `lez_registry` first, then `lez_registry_ui`. The app opened the UI and loaded
  `lez_registry` with it. In the UI: Settings saved the sequencer URL and the registry ID. The list showed every entry
  from the chain. A name search found its entry. An entry opened with "Current, read live" and "IDL available", and
  the IDL text came through the app's own `storage_module`. To make that node reach a local storage node, put a
  `bootstrap-node` entry (the local node's SPR) in `$HOME/.logos_storage/config.json` before you start Basecamp.

Not tested:

- `examples/integration-module` against a running stack and the real `lez_registry` module in Basecamp or `logoscore`.
- `Resolve.qml` against the real `lez_registry` module, in Basecamp or `logoscore`. The mock is written from the Rust
  code, so a mismatch with the real bridge would not show up. `lez_registry_ui` uses the same `logos.callModule`
  funnel, and it works against the real module in Basecamp 0.3.2 (see above).
- The C snippet. `ffi/tests/dlopen_check.c` is the repo's C check.
