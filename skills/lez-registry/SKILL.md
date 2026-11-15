---
name: lez-registry
description: Add a "what does the LEZ program registry say about this program ID?" lookup to a Logos UI module or app. Covers declaring the lez_registry dependency, calling resolveProgram, reading the JSON reply, and showing freshness, the local verify mark and "IDL unavailable". Use when code needs to name, label or check a LEZ program by its ID.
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
  "label": { "text": "counter 1.0.0 by alice | deployer | fresh | not verified on this machine", "verified": false }
}
```

- `registered: false` means nobody registered it here. `entry` and `kind` are `null`. Show "Not registered".
- `freshness`: `fresh`, `stale` (the program changed after the entry was written), `no-program`, `unknown`. Show it next
  to the name, and never render `stale` like `fresh`.
- `source`: `"live"`, or `{ "cache_age_secs": N }` when the local index answered. Show the age.
- `label.verified` is true only for a fresh entry that has a verify mark on this machine. Do not call anything else
  "verified".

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
In QML set `textFormat: Text.PlainText` on every `Text` that shows registry data, set a width and a wrap mode, and
never put the text into HTML, a shell command or a file path. Show a `source_url` to the user before making it a link.

## Check your work

- `cd <your module> && nix build .#lgx` builds the package. If the build says the icon is missing, a `ui_qml`
  module needs a 256x256 PNG named in `metadata.json` under `"icon"`.
- Nix only sees git-tracked files: `git add -N` new files first.
- `scripts/ui-shots.sh` in this repo shows how to render a QML view offscreen against a mocked core.
