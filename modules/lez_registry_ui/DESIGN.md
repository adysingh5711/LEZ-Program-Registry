# LEZ Program Registry UI: design direction

Royal minimalism. A deep ink surface, one muted gold accent, ivory type, hairlines, and a small set of
heraldic geometric patterns that appear in only six named places. The UI is an Operate surface (a person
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

Seen in Basecamp 0.3.2 on macOS: the window does not go below 800 px, so the panel is never under about 704 px
there, and the compact layout (under 560 px) appears only in the offscreen harness. The split layout and the
single-pane layout with "Back to list" were both seen in the app. The store version (home, cards, Table, entry tabs) was seen there
on 2026-11-16 at 800, 1472 and 1512 px. At 800 px there are two card columns and the facts column is under the entry. At 1472 px there
are three columns and the facts column is beside the entry.

Design target: about 700 to 1500 px and wider, with a maximum content width so that lines stay short on
a large display. The panel is narrower only in a hidden developer grid of Basecamp (two or three
modules side by side). That is not a normal case: a narrower panel must not break, and it is not a
layout target.

## Product rules the design must carry

- Objective facts only, never a ranking, score, badge of quality or delisting (C-7). Colour tells
  a state apart. It never says "better".
- Every status is drawn with a word and a mark shape. Colour is never the only carrier.
- All screens show the same trust label, taken from the reply of `resolveProgram`
  (`label { text, kind, freshness, verified, verdict }`, ADR-24, ADR-26). The UI renders the fields. It does not
  recompute them. The one exception is the third-party view, which shows that entry's own verdict (see Screens).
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
| goldDim | `#84704B` | the quieter gold of the program mark: gold at 60% over `panel`, opaque, used on `panel` only |
| ok | `#7FCBA4` | verification matches the live image ID |
| caution | `#E8955E` | stale: the entry or read is older than the live state |
| danger | `#EE8393` | mismatch: the rebuilt image differs from the live one |
| info | `#93B1EE` | an attempt failed and nothing is concluded: IDL unavailable, build failed, source unavailable |
| unknown | `textMuted` (`#B8B3C4`) | neutral: not verified here, freshness unknown. Not a failure and not a grade |
| rowHover | `raised` at 55% alpha | kept as a checked surface, but no control uses it: hover never fills a row, chip or segment (an outline or an underline instead) |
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
the panel with the lattice at 22% (`patternBand`, ADR-30) over it, the worst case behind a mark. The worst mark
on the band is `danger` at 4.4, against the 3.0 needed.

**Text on each surface (needs 4.5)**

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

**Status text on its own 14% wash, over panel (also the plate) and raised (needs 4.5)**

| Badge | on panel | on raised | on rowHover on page |
|---|---|---|---|
| gold | 5.8 | 5.0 | 5.6 |
| ok | 6.6 | 5.7 | 6.4 |
| caution | 5.6 | 4.8 | 5.5 |
| danger | 5.3 | 4.6 | 5.2 |
| info | 6.0 | 5.1 | 5.8 |
| unknown | 6.3 | 5.4 | 6.1 |

**Trust marks, non-text (needs 3.0): colour on page, panel, raised, rowHover on page, and the plate band (panel plus lattice at 22%)**

| Mark colour | page | panel | raised | rowHover | band |
|---|---|---|---|---|---|
| gold | 8.2 | 7.5 | 6.5 | 7.3 | 4.9 |
| ok | 9.6 | 8.8 | 7.6 | 8.6 | 5.8 |
| caution | 7.8 | 7.1 | 6.2 | 6.9 | 4.7 |
| danger | 7.3 | 6.7 | 5.8 | 6.5 | 4.4 |
| info | 8.6 | 7.8 | 6.8 | 7.6 | 5.1 |
| unknown | 9.0 | 8.3 | 7.1 | 8.0 | 5.4 |

**Program mark tones, non-text (needs 3.0), on the mark tile (`panel`)**

| Tone | on panel |
|---|---|
| gold `#CBA860` | 7.5 |
| goldBright `#E0C283` | 9.8 |
| goldDim `#84704B` | 3.5 |

**Boundaries (needs 3.0)**

| Pair | ratio |
|---|---|
| edgeStrong on page | 3.9 |
| edgeStrong on panel | 3.6 |
| edgeStrong on raised | 3.1 |
| goldBright (focus ring) on page | 10.7 |
| goldBright (focus ring) on panel | 9.8 |
| goldBright (focus ring) on raised | 8.5 |
| goldBright (focus ring) on rowSelected (an open card, an open row) | 8.5 |
| goldInk on gold | 8.2 |
| goldInk on goldBright | 10.7 |

`edge` (1.4 to 1.8) is decoration only: no control may rely on it as its sole boundary.

### Size, space and motion tokens

| Token | Value | Use |
|---|---|---|
| `sizeHero` / `sizeBrand` / `sizeH1` / `sizeH2` | 44 / 26 / 32 / 22 | serif sizes (see Type) |
| `sizeBody` / `sizeSmall` / `sizeData` | 14 / 12 / 13 | sans body, small text, mono data |
| `s1` to `s8` | 4, 8, 12, 16, 24, 32, 48, 72 | the 4 px grid |
| `radius` | 2 | the only corner radius |
| `hairline` | 1 | the one line weight of borders and rules |
| `controlHeight` | 36 | buttons and inputs |
| `rowHeight` | 56 | list and third-party rows |
| `headerHeight` | 56 | the header band |
| `contentMax` | 880 | width of the entry page body |
| `splitWidth` | 1000 | window width from which list and detail sit side by side |
| `compactWidth` | 560 | panel width below which fields, the plate and command blocks stack |
| `factsWidth` | 880 | width of the detail pane from which the facts column sits beside the tabs (body 832, tabs 536, column 264) |
| `cardMinWidth` / `cardHeight` | 300 / 132 | the program card plate; a shelf under `compactWidth` draws compact rows instead |
| `sealSm` / `sealMd` / `sealLg` | 14 / 24 / 56 | trust mark sizes: rows and badges, spare, the plate |
| `motionSeal` | 260 | the one authored settle, in ms |
| `motionFast` | 120 | the toggle knob, in ms |
| `patternHeader` | 0.16 | opacity of the chevrons behind the wordmark |
| `patternEmpty` | 0.12 | opacity of the lattice in an empty state and an "IDL unavailable" panel |
| `patternBand` | 0.22 | opacity of the lattice in the trust-plate band (ADR-30), the same for all six verdicts: it is not bound to the verdict |
| `verdictNames` | match, mismatch, stale, build-failed, source-unavailable, unverified | the six verdict names (ADR-26). Any other name draws as unverified |

### Type

| Role | Family | Size | Weight | Use |
|---|---|---|---|---|
| hero | Cormorant Garamond | 44 | DemiBold | reserved (`sizeHero`); no screen uses it now. Empty-state and page titles are h1 |
| brand | Cormorant Garamond | 26 | DemiBold | wordmark in the compact header |
| h1 | Cormorant Garamond | 32 | DemiBold | entry name, page titles (Settings, About), empty-state title |
| h2 | Cormorant Garamond | 22 | DemiBold | program name in a list row, section titles, the verdict title on the plate |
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
- Numerals in tables and lists use the data face so columns align. Serif names turn on lining figures
  (`font.features: ["lnum"]`), because the old-style digits of the display face read as letters in names like `hello-e2e-1794725817`.

### Space and shape

- 4 px grid: `s1` 4, `s2` 8, `s3` 12, `s4` 16, `s5` 24, `s6` 32, `s7` 48, `s8` 72.
- Rows are 56 px (`rowHeight`). The header (`components/Header.qml`) is 56 px (`headerHeight`). Controls are 36 px. Window
  gutter is `s6` (32). A section title has the ornament above it, `s3` apart, with `s4` of space above the ornament.
- Trust marks come in three sizes: `sealSm` 14 (rows, badges), `sealMd` 24, `sealLg` 56 (the plate).
- Corners are almost square (`radius` 2). Rounding is not the language: hairlines are.
- One depth cue: a 1 px `edge` line (`edgeStrong` around a control or the plate). No drop shadows, no glows, no cards inside cards.
- Lists are rows divided by hairlines, not stacks of boxes.
- Layout: in Table mode, from `splitWidth` (1000 px) the list sits left (about 40%) and the detail pane right. In Cards mode, and in
  Table mode below 1000 px, the detail replaces the list with a Back control and has the whole panel width. At the 800 px minimum
  window the panel is about 704 px, so it stacks. The narrow rules are in the table under Screens.

## Patterns and the seal

Four SVG files in `qml/assets/`, drawn in gold at fixed internal alpha. The pattern opacity ceilings
are tokens. Text must still pass the contrast table with a pattern behind it, so patterns are never
placed behind rows of data. The section-rule ornament has no file: it is line art drawn with
QML rectangles (a 6 px square turned 45 degrees, about 8 px point to point).

| File | Motif | Where | Opacity |
|---|---|---|---|
| `chevrons.svg` | stacked heraldic chevrons, tiled | the header band, behind the title | `patternHeader` 0.16 |
| `guilloche.svg` | fine rosette of looped lines | right edge of the header on wide panels, bleeding out of frame, and the crest column of the About screen | 0.8 as drawn, clip it |
| `lozenge-lattice.svg` | damask lozenge lattice, tiled | the background of an empty state or "IDL unavailable" panel, and the band behind the state mark in the trust plate | `patternEmpty` 0.12 in an empty state and an IDL panel, `patternBand` 0.22 in the plate band (ADR-30) |
| none (drawn) | the program mark: a small symmetric figure of lozenges drawn from the program ID | the fallback icon of a card and of the entry page, and a small identity mark beside a program ID (ADR-30) | gold lines and fills on `panel`, no opacity token. Built: `components/ProgramMark.qml`, drawn from `qml/ProgramMark.js` |
| none (drawn) | a 1 px hairline with one 8 px lozenge at its centre | the rule above a major section title | the hairline is the usual `edge` line, the lozenge is a gold outline, no fill pattern |
| `seal.svg` | toothed seal, guilloche ring, lozenge, check | the match mark at 56 px in the plate, the about screen, the app icon | full |

Rules:

1. Patterns appear in exactly six places (ADR-27, ADR-30): the header, empty states, the verified seal, the
   band behind the state mark in the trust plate, the lozenge ornament in a section rule, and the
   program mark. Never in dense rows: not on list rows, definition rows, forms, the IDL viewer,
   settings or buttons. So a Table row draws no program mark and no author icon.
2. A pattern container sets `clip: true`. Tiles use `Image.Tile`, rasterised by Qt SVG at the
   tile's own size.
3. Never put a pattern behind text. Two older places keep one exception each: the header wordmark
   sits on the chevrons, and an empty state shows its title and one line at `textMuted` on the
   lattice. The newer places have no exception. The trust-plate band holds the state mark only:
   the verdict and its sentence sit beside the band, on the plain panel. The band is the same for
   all six verdicts, so its strength says nothing about the state. The ornament sits above a
   section title, never under it. The program mark sits in its own tile, with no text on it.
4. The toothed seal means one thing: the verdict is `match` (the local record exists and its image ID equals the
   live one). It is never a decoration on a screen of data, and never on any other verdict. The About screen shows it
   as the module's crest, apart from any verdict.
5. Gold lines and fills only. No second hue in a pattern. The program mark has no hue of its own for each
   program: colour carries status in this UI.
6. The program mark is an identity mark, not a trust mark. The program ID alone decides its shape, so the same
   program draws the same mark on every machine and an author cannot choose it. It is the icon of a card
   with no valid author icon. Beside an author icon it stays as a small mark next to the program ID (ADR-29).
   An author icon has the same frame in all six verdicts. No seal and no state colour is drawn on it.

## The program mark

`components/ProgramMark.qml` draws it, `qml/ProgramMark.js` decides it (pure functions, so a test can check them). It is in the
code now. The program card uses it as its fallback icon and as the 20 px mark beside the short ID of a card with an author icon;
the entry page and the store home come in later steps.

- The ID is hashed (FNV-1a, then a murmur3 finaliser, two words) into a 5 x 5 grid mirrored about the vertical axis. The
  centre is always a solid lozenge, so no mark is blank. The 14 free cells take 2 bits each: empty, outline lozenge, solid
  lozenge, chevron. The same ID gives the same mark on every machine, and no author can choose it.
- Gold tones only: `gold` for solid lozenges, `goldBright` for the centre, `goldDim` for outlines and chevrons, on a `panel` tile
  with a 1 px `edge` border and the 2 px corner. There is no hue from the ID. Colour stays with status.
- Drawn with `QtQuick.Canvas`, no raster. The `size` is free (checked from 12 to 56 and at 72). Under 24 px, the identity-mark
  size is 20, every filled cell is a solid lozenge (full gold or dim gold) drawn at 0.85 of its cell, so neighbours do not touch at the tips and two
  20 px marks can be told apart.
- Screen readers: a graphic named "Program mark, drawn from the program ID", or skipped (`decorative`) when the caller names the program.
- Never in a Table row, never behind text, never with a verdict colour or seal on it (rules 1, 3 and 6 above).
- `scripts/ui-marks.qml` renders 24 sample IDs at 20, 40 and 72 px and one ID at eight sizes (`program-marks.png`, in the
  out dir of `scripts/ui-shots.sh`). `scripts/ui-store-check.qml` pins three vectors (a change to the hash redraws every
  mark), checks the symmetry and the centre, and asserts that 200 generated IDs draw 200 different marks.

## Author icons

An author can supply an icon in a listing (ADR-29). The core sends decoded RGBA pixels (`getListing`: `icon: {w, h, rgba}`, base64),
because the Basecamp host blocks `file:`, `data:` and `image:` sources for a UI module. `qml/Icons.js` decodes the base64 by hand
(`Qt.atob` corrupts binary data there) and `ProgramIcon` draws the pixels on a Canvas with `drawImage` of an image data object
(`putImageData` draws nothing in the host). A 128 px icon takes about 14 ms.

Seen in Basecamp 0.3.2 on 2026-11-16, on the local stack. The `.js` imports load under the plugin sandbox. Author icons draw on the
Canvas at 48 px on a card, at the entry's header size from a 128 px fetch, and at 40 px on a third-party row. Transparent pixels show the
panel colour. The 20 px program mark sits beside the short ID when a card has an author icon. With the storage node stopped and no
cached listing, the cards draw the program mark. The entry then says "The listing file is not available from storage now." The verdict
and the metadata stay.

- `IconLoader` asks for a listing only when a card or page needs it, never in a list call, one call at a time. A card asks for 64 px,
  the entry page for 128. A row with no `listing_cid` is never asked. After two `not-found` or `storage-unavailable` answers for one cid it
  is never asked again. Any failure, any unknown word and `none` draw the program mark; a card never shows a reason, a spinner or a
  broken frame.
- Only a deployer entry's icon is the face of a card. A claim-only card draws the program mark and never asks for a listing. A third-party
  entry's own icon belongs to that claim's own row, with "Claim by ..." beside it.
- The tile is the same in all six verdicts. No seal, ring, tint or badge is drawn on an icon, and an icon never changes a trust state.
  It never stands alone: the name, kind word and author label are in the same block.
- `scripts/ui-icons-check.qml` checks the decoder against a vector with bytes above 127 and 0, reads Canvas pixels back, and checks the
  queue rules. `scripts/ui-cards.qml` is the page that `scripts/ui-shots.sh` renders at 360, 560 and 1000 px.

## Trust label rendering

One component draws the verdict (`TrustLabel`, with `TrustSeal` for the mark) and every screen reuses it. It
renders the fields of the core reply and recomputes nothing (ADR-24, ADR-26). The two fallbacks the contract names:
a reply with no `label.verdict` (an older core) counts as a match when `label.verified` is true and as unverified
otherwise, and a verdict name the UI does not know draws as unverified, never as a match.

Six verdicts, six different silhouettes, six words. Colour is the third carrier, never the only one. The two `info`
states share a colour and differ in silhouette and word. `scripts/ui-seals.qml` draws all six at 14, 24 and 56 px,
in colour and in greyscale (`docs/screenshots/trust-seals.png` and `trust-seals-grey.png`), so the difference can be
checked without colour.

| Verdict | Mark (14 and 24 px) | At 56 px | Colour | Title on the plate | Word in a list row |
|---|---|---|---|---|---|
| `match` | filled lozenge, tick cut out | the toothed seal (`seal.svg`) | `ok` | Verified match | Verified match |
| `mismatch` | open lozenge with a cross | same lozenge, larger | `danger` | Does not match | Does not match |
| `stale` | lozenge, left half filled | same | `caution` | Stale | Stale |
| `build-failed` | open lozenge with a bar and a dot | same | `info` | Build failed | Build failed |
| `source-unavailable` | open lozenge with one diagonal slash | same | `info` | Source unavailable | Source unavailable |
| `unverified` | dotted outline, no fill | same | `unknown` (neutral) | Not verified on this machine | Not verified |

What each says, in plain words (the sentence is fixed text in `TrustLabel`; chain text such as the commit is drawn as
plain text):

- Match: rebuilt on this machine from commit {12 characters} with {builder} on {date}. The image ID equals the one on
  chain now. It does not mean the source is safe.
- Mismatch: a rebuild did not match. The entry's source or settings may be wrong, or the deployed code was built from
  something else. It does not say which.
- Stale: the program on chain changed after the entry was written, so the image ID, source and IDL may describe an older build.
- Build failed: the last rebuild did not finish. Nothing is concluded. Run the command to try again.
- Source unavailable: the source could not be fetched. Nothing is concluded. Check Settings, network use.
- Not verified: nobody has rebuilt this program on this machine yet. Run the command to check.

Rules:

- The toothed seal is for a match only and only at 56 px (pattern rule 4). The other five verdicts never wear it.
- `info` means "an attempt failed, nothing was concluded". `unknown` is neutral and means nothing was tried.
- A row that carries a cache answer draws its mark in `unknown`, with no state colour, and its word says "on file": "Match on file",
  "Mismatch on file", "Stale on file", "Build failed on file", "Unavailable on file". "Not verified" stays (nothing is on file). The
  accessible name adds "from the local index, not live". Colour is never the only cue: the word changes too.
- Accessible names: the open list row ends its name with ", open" and is selected. The scope control is a group ("Search in") of
  three radio buttons. On the plate the seal is skipped by screen readers, since the plate's text already names the verdict.
- Mark shapes (`Mark.qml`) are drawn with `QtQuick.Canvas` in one stroke, 1.5 px at small sizes, so they stay sharp. No
  Unicode glyphs or emoji as icons.

Other labels beside the verdict:

| Field | What is drawn | Colour |
|---|---|---|
| kind: deployer | solid diamond + "Deployer" (`KindBadge`) | `textMuted`. A kind is not a grade |
| kind: third party | outlined diamond + "Third party" | `textMuted` |
| freshness: fresh | the words "Current, read live", or "Current, local index N s old", no mark | `textMuted` |
| freshness: stale | the word "Stale", no mark | `caution` |
| freshness: no program or unknown | the words "Not a program" or "Freshness unknown", no mark | `info` |
| IDL available | the words "IDL available", no mark | `textMuted` |
| IDL not available, any reason | the words "IDL unavailable", no mark | `info` (not `danger`: it is not a trust failure) |
| IDL not read (third-party view) | the words "Not checked for this entry", no mark | `textMuted` |
| freshness, third-party view | from the entry's own `localMark`, which reads the header now: a result verdict (match, mismatch, build failed, source unavailable) counts only while the header holds the entry's image ID, so it reads "Current, read live"; `stale` reads "Stale"; `unverified` or no answer reads "Not checked for this entry" | as above |

A badge (`Badge`) is a 2 px radius rectangle with the status wash fill, 12 px text, 8 px side padding, 24 px high. Only the kind
badge has a mark.

One shape, one meaning. The diamond (lozenge) is for three things only: kind (deployer solid, third party outline), a verdict
(the six marks) and selection (the gold lozenge of the open row). Everything else uses words or a round mark: freshness and
IDL are words on a wash, a filter chip is a word with a cross when on, the "unsaved" and "saved" states of Settings are a ring and a
disc, and a failed read or an unavailable optional part is a ring with a bar and a dot (`alert`), never a verdict mark.

## Screens

Header, always visible: the wordmark on the left, the three tabs (Registry, Settings, About) on the right. The tabs
are text on a solid chip, the active one marked, so no pattern sits behind a control. The tabs are exposed as tabs and the active one as selected.

1. Registry (`SearchPage`: the store home, the results as cards, the table with `EntryRow`). One search field (`SearchBar`: raised fill, `edgeStrong` border, gold focus
   ring). Under it one wrapping row: "Search in" with a segmented scope control (`SegmentedScope`: Name, Author,
   Tag; a hairline box, the chosen segment filled `raised`, so it is not mistaken for the top navigation), then
   filter chips (`FilterChip`: Deployer only, With an interface (the row names an IDL CID; whether it can be fetched shows only on the entry), and Verified here only when rows carry a `verdict`; "Matched on file" for a cache answer. Open product choice: this chip tests each entry's own verdict, while the shelf tests the entry on the face of the card),
   then Clear when a query or filter is on. A chip is 28 px and outlined (hover strengthens the outline, never fills it); on, it takes `text` colour, the `raised` fill
   and a small cross. A hovered scope segment gets a 1 px underline, no fill. Filters work on the loaded rows with no core call. The count line reads "5 entries" or
   "3 of 5 entries" in Table mode, and "3 programs", "3 programs (5 entries)" or "2 of 9 programs" in Cards mode (the home has none: its ledger says
   it). A cache answer adds one hairline banner under the toolbar, in both modes: "Not live: the programs and verdicts below are from the local index, 2 h old.
   Refresh to read the chain." (the age format of the plate: s, min, h, d). After the count line sits a "Refresh from the chain" link (`Action`, link style with no side padding, so its text sits on the text edge; a Tab stop after Clear). It calls
   `listEntries` or `searchEntries` again with `full: true`, the one call that re-reads every row from the chain (rows with no
   local record otherwise keep the name and version of the first read, ADR-28). While it runs the count line says "Refreshing
   from the chain", the link reads "Refreshing" at 60% opacity and keeps keyboard focus, and the rows stay. A failed refresh keeps the
   earlier rows and puts an `info`-coloured sentence with the first 120 characters of the error, without its "error: " prefix (PlainText) in the count line; the
   link is then the retry. With no rows at all, the error panel and its Retry stand in. "/" focuses the field. Esc clears
   the query, then the chips, then a chosen shelf or tile. Down moves to the cards or the list.
   A row is two lines: name (h2) and version, then a kind diamond (solid: deployer, outlined: third party), author
   and short program ID. A fixed trust column on the right holds the mark and word of the row's `verdict`. No `verdict` key
   (an older core) draws no column at all. An unknown name draws as unverified. A cache answer draws in the neutral
   colour. The open entry's own verdict wins for its row. Below 420 px the word goes and the mark stays (the
   accessible name keeps the word). Deployer entries come first.
   The selected row has a gold lozenge at its start and the full `raised` fill. There is no bar on the row edge. A
   hovered row has no fill: it draws an outline lozenge in `textMuted` where the gold one goes, so a parked mouse never
   makes a second filled row. The keyboard focus ring (2 px `goldBright`, inset) differs from both. Third-party rows
   on the entry page follow the same rule, with the lozenge in the page margin.
   A pasted program ID shows the one primary action "Look up program {short}".
   Cards and Table (`SegmentedScope`, "Show as", after Refresh): the same rows, grouped by program or one row for each entry. Cards is the default.
   "Sort by" (`SegmentedScope`, after "Show as"; not drawn on the home, where each shelf prints its own rule): "Newest registered" (default) or "Name A to Z", in both
   modes. Cards sort by the face's registration order, or by name; Table sorts rows the same way and keeps deployer entries first. Every tie ends in the program
   ID, so equal input gives equal order. It is an order of facts, never a rank, so there is no "relevance" and no "popular".
   The choice lives in memory for the session: a saved choice would need a new key in the core's config file. In Cards mode with nothing typed and no chip on, the
   panel is the store home (`StoreHome`): a ledger strip of counts taken from the loaded rows (programs, entries, programs with an interface, programs with
   a source archive, and "verified on this machine" only when rows carry a verdict; "matched on file" for a cache answer), the shelves of the store model in their
   fixed order (`Shelf` of `ProgramCard`s, one row and "See all (n)", each printing its rule), one tile for each known tag, and one sentence
   ("Anyone can describe any program ..."). There is no hero, no carousel, no ranking and no editor's pick. With a query, a chip, "See all" or a tag tile
   the panel is the results: one card for each program in a wrapping grid (one column of compact cards under 560 px), under "All shelves" and the shelf's
   title and rule when a shelf or tile was chosen. A card's face is its deployer entry, else the newest claim ("Claim by ..."); a search lists the
   programs that have a matching row, and each keeps its face from the whole registry as last listed (`Store.withFaces`), so a search for a claim's words does not
   turn a deployer's card into "Claim by ...". When the face itself did not match, the card adds one muted line, "Found in another description". Cards open the entry by program ID, as a row does. In the split layout the open
   program's card is the one filled card. Table mode is the list below, unchanged, with the master and detail panes. The Tab order is the search field, the
   scope, the chips, Clear, Refresh, Show as, Sort by (when drawn), then the cards or tiles in reading order; Down from the field moves to the first card or row; a card opens with
   Enter or Space; an old core with no `verdict` key draws no trust mark, no Verified shelf and no verified count. States: loading draws card outlines
   (`PlaceholderRows`, kind cards), an empty registry draws "No programs registered yet" with a copy block, an error draws the error panel.
2. Entry detail (`EntryPage`). Top to bottom:
   - Back to list (when the list and detail do not sit side by side).
   - In a third-party view only, a banner (see the third-party rule below).
   - The identity block: the icon at 72 px (the author's icon from the entry's listing, else the program mark), then the name (h1,
     lining figures) and version (data face), the kind badge with the author label ("Claim by ..." in a third-party view), the short
     program ID with a copy icon, and, when an author icon is shown, the 20 px program mark beside the ID and the caption "Icon supplied by
     the author of this entry." The icon never stands without the author label and the kind word beside it, and never changes a trust state.
     A third-party entry's own icon is drawn at 40 px beside "Claim by ..." with the caption "Icon supplied by this third party, not by the deployer."; the big tile stays the program mark. Its listing text is headed "From this third party's listing, not the deployer's".
   - The trust plate (`TrustPlate`), first and above the fold even at a 600 px window height. A plain panel
     with a 1 px `edgeStrong` border and no shadow. Inside it: the verdict block (`TrustLabel`: the seal on a lattice
     band, the title in the state colour, the sentence); a rule; "Described by" (author, kind badge, one sentence on
     what a deployer entry or a third-party entry is); "Freshness" (badge and, where it applies, a note such as "Answered
     from the local index, 2 h old. The verdict above is as of that index, not a live check."). A cache answer never
     claims a live match (ADR-26, ADR-28): `match` from the index draws the neutral colour and the plain lozenge mark (no
     toothed seal), the title "Match on file, not checked live" and "The image ID equalled the one in the local index,
     2 h old. The chain was not read now."; every other recorded verdict keeps its mark and colour and its sentence
     ends "This is as of the local index, 2 h old. The chain was not read now."; "Interface" (IDL
     badge); a rule; the `lez-registry verify <program>` command block with a copy button; one line on what
     verification proves and does not prove.
   - Below the plate: the actions, "Copy program ID" (the one gold button; the plate's command block is outlined) and "Verify here"
     (opens Source and build at the same `lez-registry verify` command; nothing is run), then the tabs (`DetailTabs`, `TabPane`):
     Overview, Interface (IDL), Source and build, Versions and Registrations (with a count). Arrow keys, Home and End move
     between tabs. Under 560 px the tabs become collapsible sections (a serif title and a chevron; Overview open), because
     tabs do not fit 360 px and horizontal scroll is banned. From a pane width of 880 px (`factsWidth`) the identifiers (program ID, image ID,
     author account, loader header, registered, updated: `FactsPanel`) sit in a 264 px column beside the tabs; below that they end the Overview. A card opens its entry
     over the whole panel (the cards stay where they were, and Back puts the focus on the card that opened it), so the column shows from an 880 px panel. The table keeps its
     list beside the entry (the pane is 60% of the panel), so there it shows from a panel of about 1470 px.
   - Overview: the description on chain, then the listing when the entry names one: the author's text (plain text, line breaks kept;
     control and reordering characters dropped), the links (label and host, the full address in the data face, a copy icon; a link
     is never opened from here, because the host sandbox gives a UI module no safe way to open an external URL) and the number of
     screenshots (counted, not drawn). A listing that cannot be used is one fixed sentence ("The listing file is not available from
     storage now."); a failed icon is "The icon is not shown: ..." and the text stays; no pointer is "No listing." None of it blocks the
     page or touches the plate. Then the tags as quiet chips and the honest facts (IDL present or not, source archived or not, repository, commit).
   - Versions: "Current version V, registered T, revision N", and one sentence that the registry keeps only the current version. No history is drawn.
   - Registrations (`RegistrationsList`): the deployer's entry first, then the descriptions by others, newest registration first (the rule
     is printed). Each row: a 40 px tile, name and version, the kind badge with the author ("Claim by ..."), its own verdict (read
     for that author, never the deployer's), the registration time and, for others, what differs from the deployer entry (name, version,
     tags, description, image ID). A row opens that entry (the third-party view); Esc returns to the deployer's entry.
3. IDL panel (`IdlPanel`). Available: an instruction list (name and arguments, at most 8 rows, then "N more in the IDL
   below"), then "Show the full IDL" or "Show less" and a copy icon for the JSON. The JSON is in a `raised` block,
   data face, collapsed at 320 px. Names and types are shown only if they are plain identifiers; anything else is
   left out and counted, and the JSON still has it. Unavailable: a lattice panel with "IDL unavailable", one plain
   sentence for the reason, then the core's own reason in the data face. Nothing else on the page is hidden by it.
4. Loading, empty and error states. Nothing is ever blank and nothing loops: the loading shapes are static, so there is no motion to reduce. Each screen draws
   each state (a test, `scripts/ui-keys.qml`, pins the words; `scripts/ui-shots.sh` renders every cell at 360 to 1700 px):

   | State | Store home | Results (cards or table) | Entry |
   |---|---|---|---|
   | Loading, nothing read yet | `PlaceholderRows` kind cards: two shelf-title dashes over card outlines at the card size (compact rows under 560 px), "Reading the chain" | the same in Cards mode, three row dashes in Table mode | a name dash, two text dashes and the plate outline with "Reading the chain", at the x, width and top of the real page |
   | Loading, rows already shown (Refresh) | the cards stay, the count line says "Refreshing from the chain", the link reads "Refreshing" and keeps focus | the same | the page is read again from its top: the loading shape stands in |
   | Empty registry | `EmptyState` on the lattice: "No programs registered yet" ("No entries yet" in Table), a copy block with `lez-registry apply --author <your account> --dry-run`, "Refresh from the chain", and one line that the view only reads and writes go through the command line | the same | "No registry entry": nothing is registered for this ID, anyone may add a third-party entry |
   | Nothing matches | (the home is drawn only when nothing is typed or chosen) | `EmptyState`: "No program matches" (a query; "No entry matches" in Table) with "Clear search", or "No program matches these filters" with "Clear filters"; under it one muted line: a program appears once its author registers it, with `lez-registry register` or `lez-registry apply` | |
   | Error, nothing to show | `ErrorPanel` | `ErrorPanel` | `ErrorPanel` |
   | Error, rows already shown | the cards stay, the count line says the refresh failed (`info`, the first 120 characters of the error) and the link is the retry | the same | each part fails in place (listing, icon, IDL: below), the page and the plate stay |
   | A cache answer | a hairline banner under the toolbar: "Not live: the programs and verdicts below are from the local index, 2 h old. Refresh to read the chain." The verdict words say "on file", the marks are neutral, the ledger says "matched on file", and the verified shelf is titled "Matched on file" | the same banner, in both modes | the plate says "Match on file, not checked live" or "... as of the local index, 2 h old", and the freshness badge names the age |
   | Older core, no `verdict` key | no trust mark, no Verified shelf, no verified count, no "Verified here" chip | no trust column | the plate reads the reply as before (an old `label` is a match only when `verified` is true) |
   | Older core, no `getListing` (or no `listing_cid` key) | every card draws its program mark and nothing is asked | the same | one plain sentence in the Overview: "This entry names a listing. This version of the module does not read listings." It is not an error and the plate does not look at it |

   - Loading (`PlaceholderRows`): static dashes and hairline outlines, no spinner, no shimmer, no pulse. The one authored motion (the seal settling) does not run for a
     cache answer or a failure either.
   - Empty (`EmptyState`): the lattice with an h1 title, one muted line, an optional copy block, one button and one small muted line, no illustration. A program with third-party
     entries only has no deployer entry: the first of them opens under the third-party banner, which also says that no deployer entry exists and how many third-party entries describe the
     program. If those cannot be read, the pane says so ("No deployer entry"). An empty shelf of the home is hidden, except "Verified on this machine", which keeps one line and the
     command to run.
   - Error (`ErrorPanel`): one tone for a failed read, `info` (an attempt failed, nothing concluded), here and in the count line, with a round `alert` mark (not the build-failed diamond),
     a serif title, a plain sentence, then the core's own text second, in the data face in a selectable `raised` block. Read as an alert by a screen reader. The cases:

     | Case | Title | Buttons |
     |---|---|---|
     | sequencer unreachable | "Cannot reach the sequencer" | Retry (primary), Open Settings |
     | no sequencer URL | "No sequencer URL is set" | Open Settings (primary), Retry |
     | record layout newer than this module reads (the list reports "unsupported layout version N" with N above 2; the entry reply carries the number) | "This module is too old for this registry" | none: an update is the way out |
     | record layout older (N below 2: a stale local chain, or an old registry) | "This registry is older than this module reads" | Open Settings (primary) |
     | anything else | "The registry could not be read" (the entry page says "entry") | Retry (primary), Open Settings |

     One failing part never blocks the page: the failed part shows its own state in place. A listing that cannot be used is one fixed sentence in the Overview ("The listing file is
     not available from storage now.", "... does not match the hash on chain. It is not shown.", "... is not in a format this version reads."), a failed icon is "The icon is not shown: ..." and
     the text stays, and a card never shows either (it draws the program mark). An IDL that is not a valid IDL, does not match its hash or cannot be fetched is the lattice panel
     "IDL unavailable", one plain sentence, then the core's own reason in the data face.
5. Verify result. The verdict is the largest label of the entry page: the plate. It says what it proves and what it does
   not. The writes and the check itself run through the CLI (ADR-12); the UI shows the copyable command.
6. Register and update. The About screen has a command block per operation with a copy button. Copy confirms with
   "Copied" in `ok` for 2 s, no modal.
7. Settings. Title (h1), a "Stored in" line that wraps by path segment, then Endpoints, Optional network use and
   Trusted publishers (h2 each). A field that is empty shows its default as an italic `textHint` placeholder plus a
   plain "Not set" note; a saved or typed value is upright ivory. "Unsaved changes" (`caution`) shows next to Save
   settings when the form differs from what is stored, and "Saved" (`ok`) for 2 s after. A toggle is a 36 x 20 track
   with a gold fill when on and a text label beside it. No pattern.
8. About. The seal at 112 px and the guilloche in their own column on wide panels (900 px and up); the seal at 72 px
   above the title otherwise. Then what the registry is, Privacy ("No analytics are collected" and the three optional
   network uses with their off switches), what a match means and does not mean, and how to register or update.

### The third-party view rule

An entry written by an account that did not deploy the program is that account's claim. When one is open, the page
shows that entry's facts and nothing of the deployer's verdict:

- A banner says "This entry is by {author}, who did not deploy this program", with a link "Show the deployer's entry".
- The plate shows the verdict recorded on this machine for that author's entry (key program and author), read live. While it
  is read the title is "Reading this entry". If the core cannot answer, it shows unverified and says nothing was
  checked for this author's entry.
- The IDL and freshness were not read for that entry, so they say "Not checked for this entry". Freshness shows
  stale only when that entry's own verdict is stale.
- The verify command carries `--third-party {author}`.
- The list row of the program keeps the deployer's verdict.

### Narrow rules

The panel is the window minus 96 px, so a normal window (800 px and up) gives a panel of 704 px and more, and no rule below the 704 px row is met there. The rest keep a narrower panel (a
hidden grid of modules, or a 360 px check) from breaking. "Content" is the store page width: the panel minus 2 x `s5` (48 px), at most 1200 px. `scripts/ui-shots.sh` renders the
list, the six verdicts, the store and the entry at 360, 560, 720, 1000 and 1700 px (`w360-` to `w1700-` in the out dir).

| Panel width | What changes |
|---|---|
| any width | chips, the scope controls and the toolbar wrap onto more lines, never scroll sideways; long names wrap or elide, long hashes and IDs break into equal lines; chain text is plain text |
| 360 (the smallest check; it only has to not break) | header "LEZ", tabs take the row. Home: ledger in two columns, shelves of three compact rows (80 px, icon 40, the verdict word gone under 420 px) with "See all", tag tiles one to a row. Results: one column of compact rows. Entry: collapsible sections, fields stacked, the identifiers end the Overview |
| 560 | content 512 px, still under 560: the same compact rows and the two-column ledger. The header is still "LEZ" (it shortens under 640 px). The entry has tabs (its pane is 560 px) and stacked fields only below |
| 704 to 720 (the real minimum) | content 656 to 672 px: cards are plates (300 x 132) in two columns, the ledger in three, tiles three or four to a row, the header in full. The entry has tabs and no facts column: the identifiers end the Overview. A card's entry has the whole panel |
| 880 and up | a card's entry has the facts column (264 px) beside the tabs, body 832 px up to 1180 px |
| 1000 and up (`splitWidth`) | Table mode: list and entry side by side (the list 40%). The ledger is one row from a content width of 900 px, cards in three columns |
| 1470 and up | Table mode: the entry's pane (60%) reaches 880 px, so its facts column shows |
| 1700 | content stops at 1200 px and is centred: three card columns, the entry body at most 1180 px |

Smaller rules, whatever the width: a card or a row under 420 px keeps its trust mark and drops the word (the accessible name keeps it); plate rows and command blocks stack under 560 px;
the facts column and the entry body hold a measure of about 640 px for text.

## Interaction and accessibility

- Every control is reachable by keyboard. Focus ring: 2 px `goldBright`, 2 px offset (inset on rows and cards). It is drawn after keyboard use and not after a
  pointer press (`Theme.keyNav`, set in `Main.qml`: a key press, or a focus change no pointer press just caused, turns it on; a pointer press turns it off), so a click leaves no ring. Switching to another app and back is not keyboard use: the focus goes to nothing and back to the same item, and that draws no ring. Focus itself is
  never dropped: a pressed tile or "See all" hands it to "All shelves", Back to the card that opened the entry, and a Clear or Esc that removes the focused item to the first card or the search box.
- The five tabs of the entry page are one Tab stop (the open tab); Left, Right, Home and End move between them.
- Controls are 36 px high. Smaller by design: filter chips (28 px) and copy icons (32 px). Hover is a fill or a mark, never a
  colour shift of text alone. On a list row hover is an outline lozenge, not a fill, so only the open row is filled.
- Motion. One authored moment: a match mark settles from scale 1.06 to 1 over `motionSeal` (260 ms, OutExpo) when it
  appears. Mismatch, failure and unverified marks do not animate, so a failure does not look like an event. The toggle
  knob moves in `motionFast` (120 ms). Hover, chips, row selection, the plate and the copy confirmation (a text swap
  for 2 s) are instant. Nothing loops, pulses or shimmers. Reduced motion: Qt 6.9 has no query for it, so `Theme.reduceMotion` follows a host that offers one
  (`Qt.styleHints.reducedMotion`) and a caller can set it; while it is true the seal does not settle and the knob does not slide (`motionSeal` and `motionFast` read 0). The seal settles for a live match
  only: a cache answer (neutral), a failure and every other verdict never animate, whatever the setting.
- Text is selectable where it is data (IDs, hashes, commands). Selection colour is gold (`selectionColor: theme.gold`,
  `selectedTextColor: theme.goldInk`). Chain text is always plain text, never rich text. `Main.decode` also removes control characters and
  the characters that reorder text (U+202A to U+202E, U+2066 to U+2069) from every string of a core reply. Before this, Basecamp drew the
  author label `<i>` U+202E `lebal</i>` as "<i></i>label".
- Loading shows "Reading the chain" in `textMuted` with static placeholders. Errors from the core (strings starting
  `error: `) get a plain sentence first and the core's text second, with Retry.

### Keyboard map

Everything is reachable and operable by keyboard; `scripts/ui-keys.qml` walks the order below and asserts that each item it reaches has an accessible name.

| Key | Where | What |
|---|---|---|
| Tab, Shift+Tab | the whole view | reading order. Registry: the header tabs (Registry, Settings, About), the search field, "Search in", the chips, Clear (when drawn), Refresh, "Show as", "Sort by" (when drawn), then the cards, "See all" links and tag tiles shelf by shelf (a tile or card is one stop). Entry: Back to list, the copy icons and buttons, the open tab (the five tabs are one stop), then the panel's content. Under 560 px each section header is a stop |
| / | the registry view | focuses the search field (typed in the field it is a character) |
| Esc | the registry view | clears the query, then the chips, then a chosen shelf or tile; the focus is kept (it goes to the first card or the search box when the focused item went away) |
| Esc | the entry | from a third-party entry back to the deployer's entry; otherwise Back, when the entry replaced the list (an entry opened from a card takes the focus, so Esc works after a click too) |
| Down | the search field | the first card (Cards) or the list (Table) |
| Up, Down | the table | the previous or next row; Enter opens it |
| Enter, Space | a card, a tag tile, "See all", a chip, a button, a tab, a section header, a copy icon | the control's one action; a card opens its entry |
| Left, Right | "Search in", "Show as", "Sort by" | the previous or next choice (one Tab stop for each control, as a radio group) |
| Left, Right, Home, End | the entry's tabs | the neighbour tab (it opens, and wraps), the first, the last |
| Back to list | the entry | closes the entry; the card or row that opened it has the focus and the page is as it was |

Not built: arrow keys between cards. Tab already visits every card once, in reading order, so a grid needs no second way.

The focus ring is drawn after keyboard use only (see Interaction), and focus is never dropped.

Seen in Basecamp 0.3.2 with real key events on 2026-11-16: "/" moves to the search field. Esc clears the query. Esc goes from a
third-party entry to the deployer's entry, and from an entry back to the cards. The card that opened the entry gets the focus. Tab moves
the ring across the cards and the page scrolls to it. Right opens the next tab. Not tried there: Shift+Tab, Home, End, Up and Down in the
table, and Space.

Accessible names and roles of the store parts:

| Part | Role | Name |
|---|---|---|
| a program card | button | "{name} {version} by {author}, deployer entry or claim (no deployer entry), the verdict word (and "from the local index, not live"), no program on chain, found in another description, N other descriptions, open" |
| a shelf | group | "{title}, N programs"; its rule line and cards are read inside it |
| "See all" | button | "See all N programs under {title}" |
| a tag tile; the tile group | button; group | "{tag}, N programs"; "By tag, N tags" |
| the ledger strip | group | "What the registry holds"; each cell reads "N programs" and so on |
| the store page; the table | pane; list | "Store home" or "Programs"; "Registry entries" (both add ", from the local index, not live" for a cache answer) |
| "Search in", "Show as", "Sort by" | group of radio buttons | the label; the current choice is the description; each segment is a radio button, checked when chosen |
| a filter chip | check box | its words, checked when on |
| the search field | edit | "Search programs" |
| the entry's tabs; one tab | tab list; tab | "Entry details"; the title and count, selected when open (under 560 px: a button "{title}, expanded" or "collapsed") |
| a copy icon | button | "Copy {what}", "Copied {what}" for 2 s |
| the plate's seal, a card's trust mark, the program mark, a program icon | skipped | decorative: the verdict word, the name and the author label beside them are read instead |
| an empty state, an error panel | static text; alert | the title, then the sentence |

## Components

All in `qml/components/`; each takes `required property QtObject theme`.

| Component | Job |
|---|---|
| `Header` | the 56 px band: wordmark, tabs, chevrons, guilloche on wide panels |
| `EntryRow` | one list row: name, version, kind, author, ID, trust column, selection and hover |
| `SegmentedScope` | a small choice among a few words: "Search in" (Name, Author, Tag), "Show as" (Cards, Table), "Sort by" (Newest registered, Name A to Z). One tab stop, Left and Right move |
| `FilterChip` | a toggle filter: a word and, when on, a remove cross |
| `TrustSeal` | the mark of one verdict, six silhouettes; toothed seal only for a match at 56 px |
| `TrustLabel` | verdict title and sentence beside the seal band; the single renderer of the core's label |
| `DetailTabs`, `TabPane` | the entry page's tab bar (arrow keys, Home, End) and one panel that is a tab from 560 px and a collapsible section under it |
| `FactsPanel` | the identifiers and times of an entry: the facts column from a pane of 880 px, the end of the Overview below it |
| `RegistrationsList` | the Registrations tab: the deployer's entry and the others, each with its own verdict and what differs |
| `TrustPlate` | the framed block of the entry page: verdict, who wrote it, freshness, IDL, verify command |
| `SectionTitle` | an `Ornament` above an h2 title and an optional count |
| `Ornament` | hairline with one 8 px lozenge at its centre, drawn as line art |
| `Field` | label and selectable value; stacks below `compactWidth`; optional copy icon |
| `CopyIconButton` | 32 px copy icon with a "Copied" note for 2 s |
| `CopyBlock` | a command in the data face with a Copy command button |
| `ErrorPanel` | plain reason, technical text, Retry and Open Settings; a newer record layout has no button, an older one only Open Settings |
| `PlaceholderRows` | static loading rows and the detail outline |
| `ProgramIcon` | the icon tile: the author's icon drawn on a Canvas when there is a valid one, else `ProgramMark`. Same tile in all six verdicts. Never placed without the author label or kind word beside it |
| `ProgramCard` | one program of the store: a 300 x 132 plate (icon 48, name and version, short ID, a two-line one-liner, kind and author, trust mark and word) or, in a narrow shelf, an 80 px row with a 40 px icon. Keyboard focusable |
| `Shelf` | the ornament and serif title with a count, one rule line, one row of cards (`floor(width / 300)` columns, three rows when narrow) and "See all (n)" |
| `IconLoader` | the listing queue: one `getListing` call at a time, `icon_cached` rows first, answers kept by cid, no more asks after two storage failures |
| `IdlPanel` | instruction list and JSON, or the unavailable panel |

Smaller parts: `Mark` (the lozenge shapes), `Badge`, `KindBadge`, `FreshnessBadge`, `EmptyState` (title, line, an optional copy block, one button
and one small hint), `Action` (button and link), `Input`, `FormRow`, `Toggle`.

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
