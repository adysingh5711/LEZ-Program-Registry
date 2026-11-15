---
name: lez-registry
description: Add a "what does the LEZ program registry say about this program ID?" lookup to a Logos UI module or app. Covers declaring the lez_registry dependency, calling resolveProgram, reading the JSON reply, and showing freshness, the local verify verdict and "IDL unavailable". Use when code needs to name, label or check a LEZ program by its ID.
---

# Resolve a program through the LEZ registry

The registry answers one question for an integrator: what is known about this program ID? The lookup is read-only.
Nothing here writes to the chain. Full reference: [docs/integrate.md](../../docs/integrate.md). Working example:
[examples/integration-module](../../examples/integration-module) (a `ui_qml` module that resolves a typed ID).

## When to use

- Your module or app shows a program ID and you want a name, version, kind and freshness next to it.
- You want the program's IDL to build a form or decode an instruction, and want to know first if it can be trusted.
- Do not use it to register or update a program (that is the CLI), or to decide that an unregistered program is unsafe.

## The three steps

1. **Depend on the core module.** In `metadata.json` add `"dependencies": ["lez_registry"]`. In `flake.nix` add an input
   with the same name, `lez_registry`, pointing at the registry's flake. The two names must match exactly.
   Copy `examples/integration-module/flake.nix` and change the `url`.
2. **Call `resolveProgram`.** The argument is one JSON object as text, `{"program": "<base58 id>"}`.
   From QML: `logos.callModuleAsync("lez_registry", "resolveProgram", [JSON.stringify({ program: id })], cb)`.
   Prefer the async form. `logos` only exists inside the host, so guard with `typeof logos`.
3. **Show the reply.** Copy `examples/qml-resolve/Resolve.qml` next to your entry QML file and set its `program`
   property. The module builder copies the `qml/` directory, so keep every QML file inside it.

## Reply shape

The reply is JSON text (the bridge may encode it twice, so decode until it is an object), or text that starts with
`error: `. An `error:` string is a failed call: show it and offer a retry, never parse it.

```json
{
  "registered": true,
  "entry": { "name": "counter", "version": "1.0.0", "author_label": "alice", "idl_cid": "...", "idl_sha256": "..." },
  "kind": "deployer",
  "freshness": "fresh",
  "idl": { "status": "available", "idl": { "name": "counter", "instructions": [] } },
  "source": "live",
  "label": { "text": "counter 1.0.0 by alice | deployer | fresh | not verified on this machine", "verified": false, "verdict": "unverified" },
  "local_result": null
}
```

- `registered: false` means nobody registered it here. `entry` and `kind` are `null`. Show "Not registered".
- `freshness`: `fresh`, `stale` (the program changed after the entry was written), `no-program`, `unknown`. Show it next
  to the name, and never render `stale` like `fresh`.
- `source`: `"live"`, or `{ "cache_age_secs": N }` when the local index answered. Show the age.
- `label.verified` is true only when `label.verdict` is `match`. Do not call anything else "verified".

## The local verdict

`label.verdict` is what `lez-registry verify` found on this machine. It is one of six names:
`match`, `mismatch`, `stale`, `build-failed`, `source-unavailable`, `unverified`.

- `local_result` is `null` for `stale` and `unverified`. For the other four it is an object with `verdict`,
  `at_ms`, `image_id`, `commit`, `builder`, `rebuilt_image_id`, `elf`, `reason` and `reason_text`. A key that does not
  apply is `null`.
- Show a failure as a failure. `mismatch`, `build-failed` and `source-unavailable` are not "not verified", and never
  "verified". Say "on this machine": the verdict is a fact about this computer, not about the program or the chain.
- If `label.verdict` is missing (an older core), use `label.verified ? "match" : "unverified"`.
- If `label.verdict` is a name you do not know, show `unverified`. Never map an unknown value to `match`.
- `localMark` takes `{"program": "<base58>"}` and an optional `"author"` for a third-party entry. It returns
  `{ "mark", "verdict", "result" }`. `mark` is set only for a current match.

## List rows

Each row of `listEntries` and `searchEntries` has the entry fields, `no_program` and `verdict` (one of the six names).
A row has no `local_result`.

- `match`, `mismatch`, `build-failed`, `source-unavailable`: a result is on file on this machine and it still counts.
- `stale`: a result is on file, but the loader header now holds another image id.
- `unverified`: no result on file, or one that no longer counts, or no loader header.
- Key missing: draw no trust mark and hide any "Verified here" filter.
- A name you do not know is `unverified`. Never default to `match`. Do not call `localMark` for each row.
- With `source: { "cache_age_secs": N }` the verdict is as of the local index. Show the age.
- If `resolveProgram` gives a verdict for the open entry, it wins over the row.
- A row with no result on file shows the entry as first read. `listEntries` with `{"full": true}` reads every row again.
- Cost: 2 chain reads for each row that has a result on file.

## Showing "IDL unavailable"

`idl.status` is `available`, `unresolvable`, `hash-mismatch`, `parse-error` or `not-configured`. Only `available`
carries an `idl`. For every other status keep showing the name, version, kind and freshness, and add one line:

```
IDL unavailable (<idl.reason>)
```

A missing IDL is not a trust failure. On `hash-mismatch` the content did not match the on-chain SHA-256, so the core
module withholds it. Do not fetch the file yourself to work around that.

## Untrusted text

Every string in the reply comes from the chain or a file the chain points to, and anyone can register a program.
That includes `local_result.commit` and `local_result.builder`. `local_result.reason_text` is a fixed sentence from the
module, but show it as plain text too.
In QML set `textFormat: Text.PlainText` on every `Text` that shows registry data, set a width and a wrap mode, and
never put the text into HTML, a shell command or a file path. Show a `source_url` to the user before making it a link.

## Check your work

- `cd <your module> && nix build .#lgx` builds the package. If the build says the icon is missing, a `ui_qml`
  module needs a 256x256 PNG named in `metadata.json` under `"icon"`.
- Nix only sees git-tracked files: `git add -N` new files first.
- `scripts/ui-shots.sh` in this repo shows how to render a QML view offscreen against a mocked core.
