# Give your entry an icon, text and links

A listing is the picture, the text and the links that go with a registry entry.
It is optional. An entry with no listing works as before.

The entry holds one pointer to the listing: a CID and a SHA-256.
The files live on Logos Storage, not on the chain.
The reasons for this design are in ADR-29 in [decisions.md](decisions.md).

## Write the source

Make a small TOML file. Paths are relative to the file.

```toml
[listing]
icon = "assets/icon.png"
description = "docs/listing.txt"      # a text file. Or: description_text = "Short text."

[[listing.link]]
label = "Documentation"
url = "https://example.org/docs"

[[listing.screenshot]]
file = "assets/home.png"
caption = "Home screen"
```

You can put this table in `lez-registry.toml` (see `examples/lez-registry.toml`).
You can also keep it in its own file. The `[listing]` header is then optional.
Give `--listing` a file, or a folder that holds `listing.toml` or `lez-registry.toml`.

## Limits

| Part | Rule |
|---|---|
| Icon | PNG. Square. 64 to 256 pixels on a side. At most 64 KiB. |
| Description | Plain text. At most 4,096 bytes. A new line starts a new paragraph. No other control characters. |
| Links | At most 6. A label of 1 to 32 bytes. A URL that starts with `https://`, at most 200 bytes. |
| Screenshots | At most 4. PNG. At most 1600 by 1000 pixels and 512 KiB each. A caption of at most 80 bytes. |
| Manifest | The file the tool builds from all this. At most 16 KiB. The limits above keep it far below that. |

Only PNG is accepted. SVG, JPEG, GIF and WebP are refused.
The tool never trims a text that is too long. It tells you, and you cut it.

## Check it

```sh
lez-registry listing check lez-registry.toml
```

This works offline and sends nothing.
It reads your files, applies every limit and runs the same icon check a reader runs.
It prints every problem at once, for example:

```text
problem: icon is 100 x 50 pixels; it must be square
problem: link 1: a link is not a valid https URL
2 problems. Nothing was uploaded.
```

The exit code is 1 when there is a problem, so CI can run it.
It also checks a finished manifest file (a `.json` file that starts with `{`).
Add `--json` for a result a script can read.

## Publish it

```sh
lez-registry listing push lez-registry.toml
```

This checks the listing, uploads the icon and the screenshots, builds the manifest and uploads it.
It prints a `cid` and a `sha256`. A bad icon stops the command before the first upload.
You need a storage node (`logosctl` with `storage_module`).

## Put it on an entry

Pick one way.

- `lez-registry register ... --listing lez-registry.toml` publishes the listing and registers the entry.
- `lez-registry update --program <id> --author <account> --listing lez-registry.toml` publishes the listing and updates the entry.
- `lez-registry update ... --no-listing` takes the listing off the entry.
- `lez-registry apply --author <account>` reads the `[listing]` table of `lez-registry.toml`.
- If you already pushed a listing, give `--listing-cid <cid> --listing-sha256 <hex>` to `register` or `update`.

`--listing` is not `--manifest`. `--manifest` is the path of the guest manifest, as before.

`apply` compares by hash.
If the listing is the same as the one on the entry, it uploads nothing and says `up to date`.
If you remove the `[listing]` table, `apply` leaves the entry's listing alone. It does not clear it.
Use `update --no-listing` to clear it.

`--dry-run` shows the fee and the planned listing change.
It checks your files but uploads nothing, so the CID it shows is a placeholder.
`apply --dry-run` reads the current listing from your node or cache, if it can, to see whether anything changed.
With no node it says the listing will be published.

A change of listing counts as an update of the entry.

## Read it back

```sh
lez-registry listing get <program id>
lez-registry listing get <program id> --author <account>     # a third-party entry
lez-registry listing get <program id> -o icons/              # write the checked icon into icons/
lez-registry --json listing get <program id>
```

This reads the entry, fetches the manifest, checks it against the hash on the entry, and shows the text, the links and the icon status.
It exits 1 when the entry has no listing or the listing cannot be shown. The reason is one fixed sentence, such as
"The listing file does not match the hash on chain. It is not shown."

`lez-registry show <program id>` prints the pointer on its own line (`listing`).
`lez-registry pin <program id>` also asks your node to keep the listing files.

## What "verified" means here

`listing get` says the listing is verified when the bytes match the hash on the entry.

That proves the bytes are the ones the author named. It does not prove whose logo it is.
The registry is open. Anyone can register an entry with someone else's logo.

So a client should treat an icon as a claim by the author, not as a fact about the program.
It should show the name and the program id beside the icon, and it should never let an icon change a trust state.
Trust still comes from `lez-registry verify`, which rebuilds the code.

The icon is decoded and written again by the tool before anyone displays it.
Text and links are shown as plain text. A link is never fetched.

## When storage is down

The files are served only while some node holds them.
Keep a storage node up, and run `lez-registry pin` on your own entry.
If the files are missing, a client falls back to the program's generated mark, and the entry still resolves.
