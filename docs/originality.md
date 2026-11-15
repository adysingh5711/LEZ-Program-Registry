# Originality statement

The code, structure and text of this repository are our own work. We read one other LP-0023 attempt
(`jefdiesel/lez-program-registry`) for ideas only. No code, file layout, wording or test data was copied from it
or from any other attempt. Each borrowed idea is listed below with the record in
[decisions.md](decisions.md) that gives our own reason and our own design for it.

## Ideas credited to prior art

| Idea (our words) | Record |
| --- | --- |
| Refuse registry instructions that arrive as a nested call | [ADR-16](decisions.md#adr-16-public-messages-are-accepted-at-the-transaction-root-only) |
| Simulate, quote, send, then confirm by reading state | [ADR-17](decisions.md#adr-17-writes-simulate-quote-send-then-check-by-reading-state) |
| A project manifest and an idempotent `apply` | [ADR-18](decisions.md#adr-18-project-manifest-and-idempotent-apply) |
| A local verified mark that lapses when its basis changes | [ADR-19](decisions.md#adr-19-local-verification-marks-bind-to-the-whole-claim) |
| Look-alike flags from facts only | [ADR-20](decisions.md#adr-20-look-alike-defence-with-facts-only) |
| Cache discipline in the client | [ADR-21](decisions.md#adr-21-client-cache-discipline) |
| `doctor` and a built-in registry image id | [ADR-22](decisions.md#adr-22-doctor-and-a-built-in-registry-image-id) |
| A self-grading demo keyed to requirement numbers | [ADR-23](decisions.md#adr-23-self-grading-demo-keyed-to-requirement-numbers) |
| A ready label inside the resolve reply | [ADR-24](decisions.md#adr-24-integrator-surface-a-label-inside-the-resolve-reply) |

Ideas we considered and did not adopt are listed at the end of the same section of decisions.md.

## Reused sources

| Source | Use here | Licence |
| --- | --- | --- |
| [logos-blockchain/logos-execution-zone](https://github.com/logos-blockchain/logos-execution-zone) (LEZ) | Dependency at the tag in `pins.conf`; the local sequencer and wallet are run, not copied | MIT |
| [logos-co/spel](https://github.com/logos-co/spel) | Stock tool, unpatched, generates `idl/registry.json` | MIT or Apache-2.0 |
| [logos-co/logos-module-builder](https://github.com/logos-co/logos-module-builder) | Builds the Core and UI modules (flake inputs) | MIT or Apache-2.0 |
| [logos-co/logos-storage-module](https://github.com/logos-co/logos-storage-module) | Storage access through `logosctl` and the bundled module | MIT or Apache-2.0 |
| [logos-co/logos-basecamp](https://github.com/logos-co/logos-basecamp) | Host app the UI module is loaded into; not copied | MIT or Apache-2.0 |
| Team project Pukaar (`field-study`, [adysingh5711/pukaar](https://github.com/adysingh5711/pukaar), own work) | Shape of `scripts/lez-local.sh`, structure of `DESIGN.md` (token block, then rules), the UI screenshot approach, shape of the module flake and load check (decisions.md, Basecamp module route) | MIT or Apache-2.0 |
| Cormorant Garamond font | Bundled in `modules/lez_registry_ui/qml/assets/fonts/` | SIL OFL 1.1 (`OFL.txt` beside the font) |

Rust crate dependencies and their licences are listed in [THIRD_PARTY_LICENSES](../THIRD_PARTY_LICENSES). The
allowed set is enforced by `cargo deny check licenses` (`deny.toml`). The SVG patterns, seal and app icon are drawn
for this project.

## Checks done before submission

- Overlap check, 2026-11-15: SHA-256 of every tracked file here (206) against every tracked file of
  `jefdiesel/lez-program-registry` at commit `547f183` (260), compared by hash only. One file is byte-identical:
  `LICENSE-MIT`, the unmodified standard MIT text. No other file matches. No `.gitignore`, lockfile or empty file
  matches (we track no empty file; the other repo has two). Everything else, including all source, tests and docs,
  differs.
- The full git history was scanned for private keys, mnemonics and API tokens. No hits.
- `git ls-files` lists nothing under `.lez/` or `docs/ideation/`, and no `.env` file.
