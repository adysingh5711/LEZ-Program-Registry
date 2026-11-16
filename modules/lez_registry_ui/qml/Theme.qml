// Design tokens for the LEZ Program Registry UI. Values mirror DESIGN.md; change both together.
// Not a singleton (a singleton needs a qmldir the host may not load). Main.qml makes ONE
// `Theme { id: theme }` and hands it down as `required property Theme theme`.
import QtQuick

QtObject {
    id: t

    // Ink: surfaces, darkest to lightest. One scheme only (dark): the registry is read at a desk, often at night.
    readonly property color page: "#12131F"
    readonly property color panel: "#1A1C2C"
    readonly property color raised: "#242740"
    readonly property color edge: "#3A3E5C"        // decorative hairline, 1.4:1, never the only boundary of a control
    readonly property color edgeStrong: "#6C7196"  // control and focus boundary, >= 3:1 on every surface

    // Ivory: text.
    readonly property color text: "#F2ECDD"
    readonly property color textMuted: "#B8B3C4"
    readonly property color textFaint: "#9390A6"   // smallest text (metadata). >= 4.7:1 on every surface
    readonly property color textHint: "#9390A6"    // same hue as textFaint, set italic: placeholders and "default" hints only

    // Gold: the one accent. Links, focus, primary action, the seal.
    readonly property color gold: "#CBA860"
    readonly property color goldBright: "#E0C283"  // hover, focus ring
    readonly property color goldInk: "#12131F"      // text on a gold fill
    readonly property color goldDim: "#84704B"      // gold at 60% over panel: the quieter tone of the program mark (opaque, for use on panel only)

    // Status: objective facts, never a rank (C-7). Always drawn with a mark shape and a word, never colour alone.
    readonly property color ok: "#7FCBA4"          // verified match
    readonly property color caution: "#E8955E"     // stale, ageing
    readonly property color danger: "#EE8393"      // mismatch
    readonly property color info: "#93B1EE"        // an attempt failed, nothing concluded: build failed, source unavailable, IDL unavailable
    readonly property color unknown: textMuted     // neutral: not verified here, freshness unknown. Not a failure, not a grade

    // The six verdict names of ADR-26. Any other name is drawn as unverified, never as a match.
    readonly property var verdictNames: ["match", "mismatch", "stale", "build-failed", "source-unavailable", "unverified"]

    // Row and plate surfaces. Hover is weaker than selection so that the two never look alike (ADR-27).
    readonly property color rowHover: Qt.alpha(raised, 0.55)
    readonly property color rowSelected: raised
    readonly property color plate: panel            // trust plate surface, drawn with a 1 px edgeStrong border

    // Translucent fills for badges (status colour at 14%).
    readonly property color goldWash: Qt.rgba(0.796, 0.659, 0.376, 0.14)
    readonly property color okWash: Qt.rgba(0.498, 0.796, 0.643, 0.14)
    readonly property color cautionWash: Qt.rgba(0.910, 0.584, 0.369, 0.14)
    readonly property color dangerWash: Qt.rgba(0.933, 0.514, 0.576, 0.14)
    readonly property color infoWash: Qt.rgba(0.576, 0.694, 0.933, 0.14)
    readonly property color scrim: Qt.rgba(0.07, 0.075, 0.12, 0.72)

    // Type. Display: Cormorant Garamond (bundled, SIL OFL). Body: the platform sans. Data: platform mono.
    readonly property FontLoader displayFont: FontLoader { source: "assets/fonts/CormorantGaramond.ttf" }
    // Use as `font.family: theme.display`. If the bundled file is missing Qt substitutes its default face.
    readonly property string display: displayFont.name
    readonly property string mono: Qt.platform.os === "osx" ? "Menlo" : Qt.platform.os === "windows" ? "Consolas" : "DejaVu Sans Mono"
    readonly property int sizeHero: 44
    readonly property int sizeH1: 32
    readonly property int sizeH2: 22
    readonly property int sizeBody: 14
    readonly property int sizeSmall: 12
    readonly property int sizeData: 13
    // One character of the data face, to break long tokens at predictable points (see fitToken).
    readonly property TextMetrics monoMetrics: TextMetrics { font.family: t.mono; font.pixelSize: t.sizeData; text: "0000000000" }
    readonly property real monoChar: monoMetrics.advanceWidth / 10
    // A long token (hash, ID) that would not fit `width` px in the data face: split into equal lines, so a 64-char hash
    // becomes 32 + 32 (or 22 + 22 + 20 when narrower), never a ragged break. Short tokens come back unchanged.
    function fitToken(s, width) {
        var per = Math.max(8, Math.floor(width / monoChar) - 1)
        if (s.length <= per) return s
        var len = Math.ceil(s.length / Math.ceil(s.length / per)), out = []
        for (var i = 0; i < s.length; i += len) out.push(s.slice(i, i + len))
        return out.join("\n")
    }
    readonly property int sizeBrand: 26            // wordmark in the compact header (>= 22: the serif rule holds)

    // Space (4 px grid) and shape. Corners are nearly square; royalty comes from hairlines, not roundness.
    readonly property int s1: 4
    readonly property int s2: 8
    readonly property int s3: 12
    readonly property int s4: 16
    readonly property int s5: 24
    readonly property int s6: 32
    readonly property int s7: 48
    readonly property int s8: 72
    readonly property int radius: 2
    readonly property int hairline: 1
    readonly property int controlHeight: 36
    readonly property int rowHeight: 56
    readonly property int contentMax: 880         // body measure of the detail pane
    readonly property int splitWidth: 1000        // list and detail side by side from this window width
    readonly property int compactWidth: 560        // panel width below which fields stack and rows take two lines
    readonly property int factsWidth: 880          // width of the detail pane from which the facts column sits beside the tabs (body 832, tabs 536, column 264)
    readonly property int headerHeight: 56         // thin chrome: the host already titles the tab
    readonly property int cardMinWidth: 300       // a program card (the plate) is at least this wide, and cardHeight high
    readonly property int cardHeight: 132
    readonly property int sealSm: 14               // trust mark in rows and badges
    readonly property int sealMd: 24
    readonly property int sealLg: 56               // the seal in the trust plate

    // The one mutable token. True after a key press, false after a pointer press (Main.qml sets it): a focus ring is drawn only while it is
    // true, so a mouse click never leaves a ring and keyboard use always shows where the focus is. Focus itself is never dropped.
    property bool keyNav: false

    // Age of a cache answer, one format everywhere: "42 s", "5 min", "2 h", "3 d" (callers add "old").
    function age(s) { return s < 90 ? s + " s" : s < 5400 ? Math.round(s / 60) + " min" : s < 172800 ? Math.round(s / 3600) + " h" : Math.round(s / 86400) + " d" }

    // Motion: one authored moment (the seal settling), the rest instant. Qt has no reduced-motion query of its own (Qt 6.9 QStyleHints has none),
    // so `reduceMotion` follows a host that offers one (`Qt.styleHints.reducedMotion`, later Qt versions) and can be set by a caller; while it is
    // true the seal does not settle and the toggle knob does not slide. Nothing else here moves.
    property bool reduceMotion: Qt.styleHints.reducedMotion === true
    readonly property int motionSeal: reduceMotion ? 0 : 260
    readonly property int motionFast: reduceMotion ? 0 : 120

    // Patterns (assets/). Opacity ceilings keep them under text contrast: see DESIGN.md "Pattern rules".
    readonly property url patternGuilloche: Qt.resolvedUrl("assets/guilloche.svg")
    readonly property url patternChevrons: Qt.resolvedUrl("assets/chevrons.svg")
    readonly property url patternLattice: Qt.resolvedUrl("assets/lozenge-lattice.svg")
    readonly property url sealImage: Qt.resolvedUrl("assets/seal.svg")
    readonly property real patternHeader: 0.16
    readonly property real patternEmpty: 0.12
    readonly property real patternBand: 0.22       // lattice in the trust-plate band: one quiet strength for all six verdicts, never bound to the verdict
}
