// The trust plate of the entry page: the verdict on this machine, who wrote the entry, how fresh the read is, the
// IDL state and the verify command, in one framed block. Plain panel, 1 px edgeStrong border, no shadow.
// `resolved` is the resolveProgram reply (read, never recomputed). Below compactWidth the rows stack.
// The lozenge lattice band (ADR-27) is drawn behind the seal only, in `sealSlot` of TrustLabel. No pattern sits behind any text.
import QtQuick

Rectangle {
    id: pl
    required property QtObject theme
    property var resolved: null
    property string program: ""
    readonly property var entry: resolved ? resolved.entry : null
    readonly property string verdict: trust.verdict   // the plate's verdict, for the list row of the open entry
    readonly property bool compact: width < theme.compactWidth
    readonly property int pad: compact ? theme.s4 : theme.s5
    readonly property bool deployer: entry && entry.kind === "deployer"
    readonly property bool third: resolved !== null && resolved.thirdPartyView === true   // a third-party entry is open: facts about that entry only
    readonly property bool checked: !third || resolved.checked
    readonly property bool idlOk: resolved && resolved.idl && resolved.idl.status === "available"
    readonly property bool idlUnchecked: resolved && resolved.idl && resolved.idl.status === "not-checked"
    readonly property bool cached: resolved && resolved.source !== null && typeof resolved.source === "object"
    function age(s) { return s < 90 ? s + " s" : s < 5400 ? Math.round(s / 60) + " min" : Math.round(s / 3600) + " h" }
    readonly property string freshNote: {
        if (!resolved) return ""
        var f = resolved.freshness
        if (cached) return "Answered from the local index, " + age(resolved.source.cache_age_secs) + " old. The verdict above is as of that index, not a live check."
        if (f === "stale") return "The program on chain changed after this entry was written."
        if (f === "no-program") return "No program on chain at this ID."
        if (f === "unknown") return "The chain could not be read for this entry."
        return ""   // current and live: the badge already says so
    }
    implicitHeight: col.height + 2 * pad
    color: theme.plate
    radius: theme.radius
    border.width: theme.hairline
    border.color: theme.edgeStrong

    // One facts row: a muted label, then any content. Stacks under the label when the plate is compact.
    component Meta: Item {
        id: m
        property string label
        default property alias content: slot.data
        width: parent.width
        height: pl.compact ? lab.height + theme.s1 + slot.height : Math.max(lab.height, slot.height)
        Text { id: lab; width: 120; text: m.label; color: theme.textMuted; font.pixelSize: theme.sizeBody; topPadding: pl.compact ? 0 : 3 }
        Column {
            id: slot
            x: pl.compact ? 0 : 120 + theme.s3; y: pl.compact ? lab.height + theme.s1 : 0
            width: m.width - x
            spacing: theme.s2
        }
    }
    component Rule: Rectangle { width: parent.width; height: 1; color: theme.edge }

    Column {
        id: col
        x: pl.pad; y: pl.pad
        width: pl.width - 2 * pl.pad
        spacing: theme.s4

        TrustLabel {
            id: trust
            theme: pl.theme
            width: parent.width
            compact: pl.compact
            label: pl.resolved ? pl.resolved.label : null
            result: pl.resolved ? pl.resolved.local_result : null
            third: pl.third
            checked: pl.checked
            pending: pl.third && pl.resolved.pending
            cacheAge: pl.cached ? pl.age(pl.resolved.source.cache_age_secs) + " old" : ""
        }
        Rule {}
        Meta {
            label: "Described by"
            Flow {
                width: parent.width
                spacing: theme.s2
                Text {
                    text: pl.entry ? pl.entry.author_label : ""
                    textFormat: Text.PlainText   // chain text
                    width: Math.min(implicitWidth, parent.width)
                    elide: Text.ElideRight
                    color: theme.text; font.pixelSize: theme.sizeBody
                }
                KindBadge { theme: pl.theme; kind: pl.entry ? pl.entry.kind : "deployer" }
            }
            Text {
                width: parent.width
                text: pl.deployer ? "Written with the key of the program account itself, which the loader required when the program was deployed."
                    : "Written by this account about a program it did not deploy. It is their claim, not the deployer's."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
            }
        }
        Meta {
            label: "Freshness"
            Badge {
                visible: pl.third && pl.resolved.freshness === "unchecked"
                theme: pl.theme; label: "Not checked for this entry"; variant: "dash"; tone: theme.textMuted
            }
            FreshnessBadge { visible: !(pl.third && pl.resolved.freshness === "unchecked"); theme: pl.theme; freshness: pl.resolved ? pl.resolved.freshness : "unknown"; source: pl.resolved ? pl.resolved.source : "live" }
            Text { visible: pl.freshNote !== ""; width: parent.width; text: pl.freshNote; color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap }
        }
        Meta {
            label: "Interface"
            Badge {
                theme: pl.theme
                label: pl.idlOk ? "IDL available" : pl.idlUnchecked ? "Not checked for this entry" : "IDL unavailable"
                variant: pl.idlOk ? "open" : "dash"
                tone: pl.idlOk || pl.idlUnchecked ? theme.textMuted : theme.info
                wash: pl.idlOk || pl.idlUnchecked ? Qt.alpha(theme.textMuted, 0.14) : theme.infoWash
            }
        }
        Rule {}
        // (resolved.entry, not `entry`, in the command: that binding may lag `third` for one pass)
        CopyBlock { theme: pl.theme; width: parent.width; command: "lez-registry verify " + pl.program + (pl.third ? " --third-party " + pl.resolved.entry.author : "") }
        Text {
            width: parent.width
            text: "Verification rebuilds the program from its source with the CLI. A match proves the source builds to the image the loader holds. It does not prove the code is safe."
            color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
        }
    }
}
