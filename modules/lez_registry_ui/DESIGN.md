# LEZ Program Registry UI: design direction

Royal minimalism. A deep ink surface, one muted gold accent, ivory type, hairlines, and a small set of
heraldic geometric patterns that appear in only five named places. The UI is an Operate surface (a person
looks up a program and checks facts), so the style serves scanning first. The royalty lives in
restraint, type and a few precise details.

Surface: QML inside Logos Basecamp, dark only. No web-only features: everything below is `Rectangle`,
`Text`, `Image` (SVG), `QtQuick.Shapes` and `Canvas`.

Panel width (read from the Basecamp 0.3.2 source, ADR-27). The module fills the workspace, so the panel
is the window width minus 96 px (the sidebar and the margins). The module cannot set its own size.

| Window | Panel |
|---|---|
| 800 px, the minimum | about 704 px |
| 1600 px, the launch size | about 1504 px |
| larger or maximised | wider. There is no upper limit |

Design target: about 700 to 1500 px and wider, with a maximum content width so that lines stay short on
a large display. The panel is narrower only in a hidden developer grid of Basecamp (two or three
modules side by side). That is not a normal case: a narrower panel must not break, and it is not a
layout target.

## Product rules the design must carry

- Objective facts only, never a ranking, score, badge of quality or delisting (C-7). Colour tells
  a state apart. It never says "better".
- Every status is drawn with a word and a mark shape. Colour is never the only carrier.
- All screens show the same trust label, taken from the reply of `resolveProgram`
  (`label { text, kind, freshness, verified }`, ADR-24). The UI renders the fields. It does not
  recompute them.
- A failure of one part never blocks the page: "IDL unavailable (reason)" sits beside the metadata.
- Writes (register, update) and verification run through the CLI (ADR-12). The UI shows a
  copyable command and says what a result does and does not prove.

## Tokens

All tokens live in `qml/Theme.qml` as read-only properties. This table mirrors that file.

### Colour

| Token | Value | Use |
|---|---|---|
| page | `#12131F` | window background |
| panel | `#1A1C2C` | header, detail pane, cards of data |
| raised | `#242740` | hover row, input, code block |
| edge | `#3A3E5C` | decorative hairline between rows and sections |
| edgeStrong | `#6C7196` | border of a control (input, button, focus-less outline) |
| text | `#F2ECDD` | primary text (ivory) |
| textMuted | `#B8B3C4` | secondary text |
| textFaint | `#9390A6` | smallest metadata (program ID, timestamps) |
| textHint | `#9390A6` | same value as textFaint, set italic: placeholders and "default" hints only |
| gold | `#CBA860` | the one accent: link, primary action, selected row marker, seal |
| goldBright | `#E0C283` | hover and keyboard focus ring |
| goldInk | `#12131F` | text on a gold fill |
| ok | `#7FCBA4` | verification matches the live image ID |
| caution | `#E8955E` | stale: the entry or read is older than the live state |
| danger | `#EE8393` | mismatch: the rebuilt image differs from the live one |
| info | `#93B1EE` | an attempt failed and nothing is concluded: IDL unavailable, build failed, source unavailable |
| unknown | `textMuted` (`#B8B3C4`) | neutral: not verified here, freshness unknown. Not a failure and not a grade |
| rowHover | `raised` at 55% alpha | hovered list row. Weaker than the selected fill |
| rowSelected | `raised` | selected list row |
| plate | `panel` | trust-plate surface, drawn with a 1 px `edgeStrong` border |

Washes (`goldWash`, `okWash`, `cautionWash`, `dangerWash`, `infoWash`) are the status colour at 14% alpha,
used as the badge fill. `scrim` dims the window behind a copy confirmation.

Gold is rare on purpose: one primary action per screen, the selected-row marker, links, the seal.
When gold is everywhere it stops reading as royal.

### Contrast (WCAG 2.2, computed from Theme.qml)

`python3 scripts/ui-contrast.py` reads the hex values of `qml/Theme.qml` and prints the tables below. It exits 1
when a text pair is under 4.5:1 or a mark or boundary pair is under 3:1. Run it whenever a colour changes.
AA needs 4.5:1 for text under 24 px and 3:1 for large text and for non-text boundaries and marks. Every
cell passes. `rowHover` is `raised` at 55% over the surface under the row (page or panel). The plate band is
the panel with the lattice at 12% over it, the worst case behind a mark.

**Text on each surface** (4.5)

| Foreground | page | panel | raised | rowHover on page | rowHover on panel |
|---|---|---|---|---|---|
| text `#F2ECDD` | 15.6 | 14.3 | 12.4 | 13.9 | 13.3 |
| textMuted `#B8B3C4` | 9.0 | 8.3 | 7.1 | 8.0 | 7.6 |
| textFaint `#9390A6` | 6.0 | 5.4 | 4.7 | 5.3 | 5.0 |
| textHint `#9390A6` | 6.0 | 5.4 | 4.7 | 5.3 | 5.0 |
| unknown `#B8B3C4` | 9.0 | 8.3 | 7.1 | 8.0 | 7.6 |
| gold `#CBA860` | 8.2 | 7.5 | 6.5 | 7.3 | 6.9 |
| goldBright `#E0C283` | 10.7 | 9.8 | 8.5 | 9.5 | 9.1 |
| ok `#7FCBA4` | 9.6 | 8.8 | 7.6 | 8.6 | 8.2 |
| caution `#E8955E` | 7.8 | 7.1 | 6.2 | 6.9 | 6.6 |
| danger `#EE8393` | 7.3 | 6.7 | 5.8 | 6.5 | 6.2 |
| info `#93B1EE` | 8.6 | 7.8 | 6.8 | 7.6 | 7.3 |

**Status text on its own 14% wash** (badge and plate, 4.5)

| Badge | on panel | on raised | on rowHover on page |
|---|---|---|---|
| gold | 5.8 | 5.0 | 5.6 |
| ok | 6.6 | 5.7 | 6.4 |
| caution | 5.6 | 4.8 | 5.5 |
| danger | 5.3 | 4.6 | 5.2 |
| info | 6.0 | 5.1 | 5.8 |
| unknown | 6.3 | 5.4 | 6.1 |

**Trust marks** (non-text, 3.0)

| Mark colour | page | panel | raised | rowHover | band |
|---|---|---|---|---|---|
| gold | 8.2 | 7.5 | 6.5 | 7.3 | 6.0 |
| ok | 9.6 | 8.8 | 7.6 | 8.6 | 7.1 |
| caution | 7.8 | 7.1 | 6.2 | 6.9 | 5.8 |
| danger | 7.3 | 6.7 | 5.8 | 6.5 | 5.4 |
| info | 8.6 | 7.8 | 6.8 | 7.6 | 6.3 |
| unknown | 9.0 | 8.3 | 7.1 | 8.0 | 6.7 |

**Boundaries and gold fill** (edgeStrong 3.0, goldInk text 4.5)

| Pair | ratio |
|---|---|
| edgeStrong on page | 3.9 |
| edgeStrong on panel | 3.6 |
| edgeStrong on raised | 3.1 |
| goldInk on gold | 8.2 |
| goldInk on goldBright | 10.7 |

`edge` (1.4 to 1.8) is decoration only: no control may rely on it as its sole boundary.

### Type

| Role | Family | Size | Weight | Use |
|---|---|---|---|---|
| hero | Cormorant Garamond | 44 | DemiBold | About and empty-state title (once per screen) |
| brand | Cormorant Garamond | 26 | DemiBold | wordmark in the compact header |
| h1 | Cormorant Garamond | 32 | DemiBold | entry name on the detail pane |
| h2 | Cormorant Garamond | 22 | DemiBold | program name in a list row, section titles |
| body | platform sans (Qt default) | 14 | Normal | all running text, labels, buttons |
| small | platform sans | 12 | Normal | badges, metadata, helper text |
| data | platform mono (Menlo, Consolas, DejaVu Sans Mono) | 13 | Normal | program IDs, hashes, CLI commands, IDL JSON |

- The serif is the only expressive element of the type. It is used from 22 px up. Never below.
  Sizes use `font.pixelSize`, so they do not drift with the host.
- Cormorant Garamond is bundled (`qml/assets/fonts/`, SIL OFL, licence text beside it). Its glyphs
  are small, so 22 px is its smallest use. A variable font: weights come from `font.weight`.
- Body measure 65 to 75 characters: the detail pane caps at `contentMax` (880 px) and text columns
  at about 640 px.
- No kicker or eyebrow line above a title. No all-caps labels. No gradient text.
- Numerals in tables and lists use the data face so columns align.

### Space and shape

- 4 px grid: `s1` 4, `s2` 8, `s3` 12, `s4` 16, `s5` 24, `s6` 32, `s7` 48, `s8` 72.
- Rows are 56 px (`rowHeight`). The header (`components/Header.qml`) is 56 px (`headerHeight`); below about 640 px the wordmark shortens to "LEZ" and the tabs take the row. Controls are 36 px. Window gutter is `s6` (32). Space above a section title is
  `s6`, below it `s3`.
- Trust marks come in three sizes: `sealSm` 14 (rows, badges), `sealMd` 24, `sealLg` 56 (the plate).
- Corners are almost square (`radius` 2). Rounding is not the language: hairlines are.
- One depth cue: a 1 px `edge` line. No drop shadows, no glows, no cards inside cards.
- Lists are rows divided by hairlines, not stacks of boxes.
- Layout: below `compactWidth` (560 px) fields stack (label over value) and rows take two lines. From `splitWidth` (1000 px) the list sits left (about 40%) and the detail pane right. Below
  it the screens stack and the detail replaces the list with a back control. At the 800 px minimum
  window the panel is about 704 px, so it stacks.

## Patterns and the seal

Four SVG files in `qml/assets/`, drawn in gold at fixed internal alpha. The pattern opacity ceilings
are tokens. Text must still pass the contrast table with a pattern behind it, so patterns are never
placed behind rows of data. The section-rule ornament has no file: it is line art drawn with
QML rectangles (a 6 px square turned 45 degrees, about 8 px point to point).

| File | Motif | Where | Opacity |
|---|---|---|---|
| `chevrons.svg` | stacked heraldic chevrons, tiled | the header band, behind the title | `patternHeader` 0.16 |
| `guilloche.svg` | fine rosette of looped lines | right edge of the header, bleeding out of frame, and the empty-state hero | 0.8 as drawn, clip it |
| `lozenge-lattice.svg` | damask lozenge lattice, tiled | the background of an empty state or "IDL unavailable" panel, and the band behind the state mark in the trust plate | `patternEmpty` 0.12 |
| none (drawn) | a 1 px hairline with one 8 px lozenge at its centre | the rule above a major section title | the hairline is the usual `edge` line, the lozenge is a gold outline, no fill pattern |
| `seal.svg` | toothed seal, guilloche ring, lozenge, check | the verified mark, the about screen, the app icon | full |

Rules:

1. Patterns appear in exactly five places (ADR-27): the header, empty states, the verified seal, the
   band behind the state mark in the trust plate, and the lozenge ornament in a section rule. Never
   in dense rows: not on list rows, definition rows, forms, the IDL viewer, settings or buttons.
2. A pattern container sets `clip: true`. Tiles use `Image.Tile`, rasterised by Qt SVG at the
   tile's own size.
3. Never put a pattern behind text. Two older places keep one exception each: the header wordmark
   sits on the chevrons, and an empty state shows its title and one line at `textMuted` on the
   lattice. The two newer places have no exception. The trust-plate band holds the state mark only:
   the verdict and its sentence sit beside the band, on the plain panel. The ornament sits above a
   section title, never under it.
4. The seal means one thing: the local `verified.json` mark exists and its image ID equals the live
   one. It is never a decoration, never on an unverified or stale entry.
5. Gold lines and fills only. No second hue in a pattern.

## Trust label rendering

One component renders the label and every screen reuses it (`TrustLabel`, built in P4-06).

| Field | What is drawn | Colour |
|---|---|---|
| `kind`: deployer | solid diamond 8 px + "Deployer" | textMuted. Both kinds are neutral: a kind is not a grade |
| `kind`: third party | outlined diamond 8 px + "Third party" | textMuted |
| `freshness` | age in words ("read 4 s ago", "header 12 min old") | textMuted when current, `caution` when the core marks it stale, `info` when unknown |
| `verified`: match | the mini seal (lozenge with check, 14 px) + "Verified match" | `ok` |
| `verified`: mismatch | lozenge with a cross + "Mismatch" | `danger` |
| `verified`: stale | half-filled lozenge + "Stale" | `caution` |
| `verified`: build failed | open lozenge with a dash + "Build failed" | `info` |
| `verified`: source unavailable | open lozenge with a dash + "Source unavailable" | `info` |
| `verified`: none | dotted lozenge + "Not verified on this machine" | `unknown` |
| IDL available | "IDL available" | textMuted |
| IDL not available (any reason) | open lozenge with a dash + "IDL unavailable" + reason line | `info` (not `danger`: it is not a trust failure) |

Mark shapes are drawn with `QtQuick.Shapes` (or `Canvas`) in one 1.5 px stroke weight, so they stay
sharp at any scale. No Unicode glyphs or emoji as icons. A badge is a 2 px radius rectangle with the
status wash fill, 12 px text, a 12 px mark, 8 px side padding, 24 px high.

## Screens (what the direction asks of each)

1. Search and list. Header band with the title (hero) and a single search field (raised fill,
   `edgeStrong` border, gold focus ring). Under it one wrapping row: "Search in" with a segmented scope
   control (Name, Author, Tag: a hairline box, the chosen segment filled `raised`, so it is not mistaken for the
   top navigation), then filter chips (Deployer only, IDL available, and Verified here only when rows carry a
   `verdict`). A chip is 28 px, outlined; on, it takes `text` colour, a solid diamond and a cross that removes it.
   Clear shows when a query or filter is on. Filters work on the loaded rows with no core call, and the count line
   reads "3 of 5 entries". "/" focuses the field and Esc clears the query, then the filters. Rows (`EntryRow`): program name (h2) and version, then a kind diamond (solid: deployer, outlined:
   third party), author and program ID in data face. A fixed trust column on the right holds the mark and word of the
   row's `verdict`: no key (older core) draws nothing, an unknown name draws as unverified, a cache answer draws the
   mark and word in the neutral colour, and the open entry's own verdict wins for its row. Below 420 px the word
   goes and the mark stays. Deployer-kind entries first. Selected row: a gold
   lozenge mark at the start of the row and the full `raised` fill (ADR-27). There is no bar on the
   row edge. A hovered row gets a weaker fill, so hover and selection never look the same, and the
   keyboard focus ring differs from both. Empty result: lattice, one line, no illustration.
2. Entry detail. Name (h1), label row, a definition list (author, kind, program ID, image ID,
   source repo and commit, build config, timestamps) in the data face for values, third-party
   entries as plain rows, the IDL panel, and the `lez-registry verify <P>` command block with a
   copy button.
3. IDL panel. Available: pretty-printed JSON in a `raised` block, data face, scrollable. Unavailable:
   lattice background, "IDL unavailable", the reason, and nothing else is hidden above it.
4. Verify result. Verdict as the largest label of the screen, with a plain sentence under it for what it
   proves and what it does not (from the disclosure text). The seal shows only for a match, with the one
   authored motion. The seal settles from scale 1.06 to 1 over `motionSeal` (260 ms, OutExpo).
5. Register and update. A command block per operation with the fields filled from the form and a
   copy button. Copy confirms with a one-line `ok` text for 2 s, no modal.
6. Settings. Plain two-column form rows (sequencer, storage, registry ID, trusted publishers,
   network toggles). No pattern. A toggle is a 36 x 20 track with a gold fill when on and a
   text label beside it.
7. About. The seal at 112 px, the disclosures, "No analytics", what a match proves. The one place the
   guilloche appears at full size beside body text, set in its own column.

## Interaction and accessibility

- Every control is reachable by keyboard. Focus ring: 2 px `goldBright`, 2 px offset. Never removed.
- Hit targets at least 36 px high. Hover is a fill, never a colour shift of text alone. On a list
  row the hover fill is weaker than the selected fill.
- Motion: one authored moment (the seal). All other state changes are instant or `motionFast`
  (120 ms) opacity. Nothing loops or pulses. Qt has no reduced-motion query, so there is nothing to
  skip: the only animation is the single settle.
- Text is selectable where it is data (IDs, hashes, commands). Selection colour is gold
  (`selectionColor: theme.gold`, `selectedTextColor: theme.goldInk`).
- Loading shows a one-line `textMuted` "Reading the chain" with no spinner. Errors from the core
  (strings starting `error: `) show their text in `danger` beside a retry control.

## QML rules for implementers

- `Main.qml` creates one `Theme { id: theme }`; every page and component declares
  `required property Theme theme` (files in `qml/components/` declare it `QtObject`: `import ".."` makes a second Theme type that pages cannot assign). Do not make it a singleton (the host may not load a qmldir with
  a singleton).
- Do not name a property `onX` (QML reads it as a signal handler): that is why the token is
  `goldInk`, not `onGold`.
- Use `font.family: theme.display` for headings and `theme.mono` for data. `font.families` does not
  exist in Qt 6.9.
- Packaging: with `"view": "qml/Main.qml"` the module builder copies the whole `qml/` directory. With
  a root `Main.qml` it copies only that one file, so Theme.qml, the pages and the assets would not
  ship. Keep every QML file and asset inside `qml/`. Only git-tracked files are visible to the
  flake build: `git add` before `nix build`.
- Colours and sizes come from `theme`. No literal colours in pages or components.
- Check: load `qml/Theme.qml` with the Qt 6.9.2 `qmlscene` or `qml` binary (the nix store paths used by
  field-study `scripts/ui-shots.sh`).

## Provenance

The structure of this file follows field-study `DESIGN.md` (a token block, then rules). Palette, type,
patterns and seal are our own. The trust-label idea is ADR-24.
