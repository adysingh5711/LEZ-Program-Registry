// The verdict of one entry on this machine: seal, title and one plain sentence. Renders what the core sent
// (docs/integrate.md "Local verdict"); nothing is recomputed here except the two fallbacks the contract names:
//   - no `label.verdict` (older core): `label.verified` true -> match, else unverified;
//   - a name this UI does not know -> unverified. An unknown value is never shown as a match.
// `label` is resolveProgram's `label`, `result` its `local_result` (null unless a run is on file).
// Wording is fixed text here. Chain text (commit, builder) is shown PlainText.
import QtQuick

Item {
    id: t
    required property QtObject theme
    property var label: null
    property var result: null
    property bool third: false              // the entry is a third party's: the sentences say "this author's entry"
    property bool checked: true             // false: the core could not give a verdict for this entry (nothing was checked)
    property bool pending: false            // the verdict is still being read
    property string cacheAge: ""            // e.g. "2 h old" when the reply came from the local index, else "" (ADR-28: as of that index, never live)
    property bool compact: false            // narrow plate: the sentence moves under the seal
    readonly property string verdict: {
        if (!label) return "unverified"
        var v = label.verdict
        if (v === undefined || v === null) return label.verified === true ? "match" : "unverified"
        return theme.verdictNames.indexOf(v) >= 0 ? v : "unverified"
    }
    readonly property var titles: ({
        "match": "Verified match", "mismatch": "Does not match", "stale": "Stale", "build-failed": "Build failed",
        "source-unavailable": "Source unavailable", "unverified": "Not verified on this machine"
    })
    readonly property bool cached: cacheAge !== ""
    readonly property bool cachedMatch: cached && verdict === "match" && !pending && checked   // the one state that would claim a live read
    readonly property string title: pending ? "Reading this entry" : cachedMatch ? "Match on file, not checked live" : titles[verdict]
    readonly property color tone: seal.tone
    readonly property string when: result && result.at_ms ? new Date(result.at_ms).toISOString().slice(0, 16).replace("T", " ") + " UTC" : ""
    readonly property string why: result && result.reason_text ? result.reason_text + " " : ""
    readonly property string sentence: {
        var s = base
        return cached && !cachedMatch && !pending && checked ? s + " This is as of the local index, " + cacheAge + ". The chain was not read now." : s
    }
    readonly property string base: {
        if (pending) return "Reading the verdict recorded on this machine for this author's entry."
        if (!checked) return "Nothing was checked for this author's entry: the core gave no verdict for it. Run the command below to check."
        var run = when !== "" ? " on " + when : ""
        switch (verdict) {
        case "match":
            return "Rebuilt on this machine" + (result && result.commit ? " from commit " + result.commit.slice(0, 12) : "")
                + (result && result.builder ? " with " + result.builder : "") + run
                + (cachedMatch ? ". The image ID equalled the one in the local index, " + cacheAge + ". The chain was not read now."
                               : ". The image ID equals the one on chain now.") + " This does not mean the source is safe."
        case "mismatch":
            return "A rebuild on this machine" + run + " did not match. " + why
                + "The entry's source or settings may be wrong, or the deployed code was built from something else. This does not say which."
        case "stale":
            return "The program on chain changed after this entry was written, so the image ID, source and IDL here may describe an older build. Ask the author to update the entry."
        case "build-failed":
            return "The last rebuild on this machine" + run + " did not finish, so nothing is concluded about the program. Run the command below to try again."
        case "source-unavailable":
            return "The source could not be fetched on this machine" + run + ", so nothing is concluded about the program. " + why
                + "Check Settings, network use, then run the command below again."
        }
        return third ? "Nobody has rebuilt this author's entry on this machine yet. Run the command below to check."
            : "Nobody has rebuilt this program on this machine yet. Run the command below to check."
    }
    implicitHeight: compact ? sealSlot.height + theme.s3 + words.height : Math.max(sealSlot.height, head.height + theme.s1 + words.height)
    Accessible.role: Accessible.StaticText
    Accessible.name: title + ". " + sentence

    // sealSlot: the lozenge lattice band of ADR-27, the only pattern on the plate. It sits behind the mark, clipped, at
    // patternEmpty, and the verdict and its sentence are beside it on the plain panel, so no text is over a pattern.
    // The band is the same quiet gold for all six verdicts on purpose: it carries no state, so a failure never gets a
    // calmer or a livelier band than a match, and the state stays in the mark's shape, the word and the colour. (A
    // stronger band for match would make the plate lean towards success; none for failures would make the band read as
    // a reward.) Mark-on-band contrast is checked by scripts/ui-contrast.py (band = gold at patternEmpty over the plate).
    Item {
        id: sealSlot
        readonly property int pad: t.compact ? theme.s1 : theme.s2
        width: theme.sealLg + 2 * pad; height: width
        clip: true
        Image {   // shifted so a lozenge of the lattice is centred on the mark
            x: ((sealSlot.width / 2 - 24) % 48) - 48; y: x
            width: sealSlot.width + 48; height: width
            source: theme.patternLattice
            fillMode: Image.Tile
            opacity: theme.patternEmpty
        }
        Rectangle { anchors.fill: parent; color: "transparent"; radius: theme.radius; border.width: theme.hairline; border.color: theme.edge }
        TrustSeal { id: seal; anchors.centerIn: parent; theme: t.theme; verdict: t.verdict; neutral: t.cachedMatch; size: t.theme.sealLg; label: t.title; decorative: true }
    }
    Text {
        id: head
        x: sealSlot.width + theme.s4
        y: t.compact ? (sealSlot.height - height) / 2 : 0
        width: t.width - x
        text: t.title
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: t.tone
        font.family: theme.display
        font.pixelSize: theme.sizeH2
        font.weight: Font.DemiBold
    }
    // The sentence sits under the title beside the seal on a wide plate, full width under the seal when compact.
    Text {
        id: words
        x: t.compact ? 0 : head.x
        y: t.compact ? sealSlot.height + theme.s3 : head.height + theme.s1
        width: t.width - x
        text: t.sentence
        textFormat: Text.PlainText   // commit and builder come from the chain
        wrapMode: Text.Wrap
        color: theme.text
        font.pixelSize: theme.sizeBody
        lineHeight: 1.35
    }
}
