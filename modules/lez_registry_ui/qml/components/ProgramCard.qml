// One program in the store (ADR-30): a card per program, drawn from a group of Store.js (the face entry plus the other
// descriptions). Chain text is PlainText. It carries the honesty minimum on every card: name, version, short program ID, the kind
// word with its diamond and the author label ("Claim by ..." when no deployer entry exists), and the trust mark with its word.
//   - wide (a plate, theme.cardMinWidth x theme.cardHeight): icon 48, name and version, short ID, a two-line one-liner, then a
//     hairline and the kind and author on the left, the trust mark and word on the right;
//   - compact (the shelf is under theme.compactWidth wide: one column): a row of 80 px, icon 40, three text lines, a hairline under it. Under
//     420 px the verdict word leaves the trust column (the mark and the accessible name stay), as in EntryRow.
// Icon: only a deployer entry's author icon is the face of a program (`icons.peek` of the face's listing_cid). A claim-only card
// draws the program mark and is never asked for a listing. With an author icon, a 20 px program mark sits beside the short ID.
// The tile is the same in all six verdicts. Trust follows ADR-28: a cache answer (`fromCache`) says "on file" and has no state colour.
// No verdict key (older core): no trust mark. States: hover = edge outline (plate) or the hover wash (row), selected (the open program) = the raised fill and a strong outline,
// keyboard focus = a 2 px ring. Keyboard: Tab, Enter and Space open it. No shadow, no stripe, no pattern behind text.
import QtQuick
import "../Store.js" as Store

Item {
    id: c
    required property QtObject theme
    required property var group              // one element of Store.group(rows): { program, face, others, size, claimOnly, noProgram, verdict }
    property var icons: null                 // an IconLoader, or null (no icons: every card draws its mark)
    property bool fromCache: false
    property bool selected: false            // the program open in the detail pane (split layout): the one filled card, as the open row of the table
    signal activated(string program)

    readonly property var face: group.face
        property bool compact: false             // the shelf decides: one column of rows when its own width is under theme.compactWidth
    readonly property bool tight: compact && width < 420
    readonly property string verdict: group.verdict === undefined ? "" : group.verdict
    readonly property string verdictWord: Store.verdictWord(verdict, fromCache)
    readonly property string kindText: group.claimOnly ? "Claim by " + Store.str(face.author_label) : (tight ? "Deployer" : "Deployer entry") + " · " + Store.str(face.author_label)
    readonly property string idText: Store.shortId(group.program)
    // The facts after the short ID: a claim-only program says so (no deployer entry wrote it), then no code on chain, then the other descriptions.
    // A search result whose program the last full list did not hold (`unread`) does not know whether a deployer entry exists: it says so.
    readonly property string noDeployer: group.unread === true ? "deployer entry not read" : "no deployer entry"
    readonly property string extra: (group.claimOnly ? [noDeployer] : []).concat(group.noProgram ? ["no program on chain"] : [],
        group.size > 1 ? ["+" + (group.size - 1) + (group.size === 2 ? " other description" : " other descriptions")] : []).join(", ")
    readonly property string cid: group.claimOnly ? "" : Store.str(face.listing_cid)
    readonly property var icon: { if (!icons || cid === "") return null; icons.version; var l = icons.peek(cid); return l ? l.icon : null }
    readonly property int iconSize: compact ? 40 : 48
    // A search or a chip matched another description of this program, not the face drawn here (Store.withFaces): one muted line says so.
    readonly property bool matchOther: group.matchOther === true

    implicitHeight: compact ? 80 + (extra !== "" ? 16 : 0) + (matchOther ? 16 : 0) : theme.cardHeight
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: Store.str(face.name) + " " + Store.str(face.version) + " by " + Store.str(face.author_label) + ", "
        + (group.claimOnly ? "claim, " + noDeployer : "deployer entry")
        + (verdictWord !== "" ? ", " + verdictWord + (fromCache ? ", from the local index, not live" : "") : "")
        + (group.noProgram ? ", no program on chain" : "") + (matchOther ? ", found in another description" : "") + (group.size > 1 ? ", " + (group.size - 1) + " other " + (group.size === 2 ? "description" : "descriptions") : "")
        + (selected ? ", open" : "")
    Accessible.onPressAction: activated(group.program)
    Keys.onReturnPressed: activated(group.program)
    Keys.onEnterPressed: activated(group.program)
    Keys.onSpacePressed: activated(group.program)

    function want() { if (icons && cid !== "" && visible) icons.request(face, icons.cardSize) }
    onCidChanged: want()
    onVisibleChanged: want()
    Component.onCompleted: want()
    Component.onDestruction: if (icons && cid !== "") icons.release(cid)

    Rectangle {   // the plate (wide) or the hover wash and hairline (compact)
        anchors.fill: parent
        radius: theme.radius
        color: c.selected ? theme.rowSelected : c.compact ? "transparent" : theme.panel
        border.width: c.compact && !c.selected ? 0 : theme.hairline
        border.color: hover.hovered || c.selected ? theme.edgeStrong : theme.edge
    }
    Rectangle { visible: c.compact; anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: theme.hairline; color: theme.edge }

    ProgramIcon {
        x: c.compact ? theme.s2 : theme.s3
        y: c.compact ? theme.s2 + 2 : theme.s3
        theme: c.theme; program: c.group.program; icon: c.icon; size: c.iconSize; decorative: true
    }

    // text column: left edge after the icon, right edge before the trust column (compact) or the card edge (wide)
    Item {
        id: col
        x: (c.compact ? theme.s2 : theme.s3) + c.iconSize + theme.s3
        y: c.compact ? theme.s2 : 10
        width: parent.width - x - (c.compact ? trust.width + theme.s2 + theme.s2 : theme.s3)
        height: parent.height - y

        Item {   // line 1: name and version
            id: line1
            width: parent.width; height: 26
            Text {
                id: nm
                text: c.face.name
                width: Math.min(implicitWidth, parent.width - ver.width - theme.s2)
                elide: Text.ElideRight
                textFormat: Text.PlainText
                color: theme.text
                font.family: theme.display
                font.pixelSize: theme.sizeH2
                font.weight: Font.DemiBold
                font.features: ["lnum"]
            }
            Text {
                id: ver
                width: Math.min(implicitWidth, Math.floor(parent.width * 0.4))   // a 32-byte version never runs into the trust column
                elide: Text.ElideRight
                x: nm.width + theme.s2
                y: nm.baselineOffset - baselineOffset
                text: c.face.version
                textFormat: Text.PlainText
                color: theme.textMuted
                font.family: theme.mono
                font.pixelSize: theme.sizeSmall
            }
        }
        Text {   // the one-liner: the first line of the description. Wide: up to two lines. Compact: one.
            id: blurb
            y: line1.height + 2
            width: parent.width
            height: c.compact || c.matchOther ? 16 : 32
            text: Store.oneLiner(c.face.description)
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            maximumLineCount: c.compact || c.matchOther ? 1 : 2
            elide: Text.ElideRight
            lineHeight: 16; lineHeightMode: Text.FixedHeight
            color: theme.textMuted
            font.pixelSize: theme.sizeSmall
        }
        Row {   // short ID, the small program mark beside an author icon, and a fact (compact: the kind line comes first)
            id: idRow
            visible: !c.compact
            y: line1.height + 2 + blurb.height + 2
            width: parent.width; height: 20
            spacing: theme.s2
            ProgramMark { visible: c.icon !== null; theme: c.theme; program: c.group.program; size: 20; decorative: true }
            Text { text: c.idText; color: theme.textFaint; font.family: theme.mono; font.pixelSize: theme.sizeSmall; anchors.verticalCenter: parent.verticalCenter }
            Text {
                visible: c.extra !== ""
                text: c.extra
                color: c.group.noProgram ? theme.info : theme.textMuted
                font.pixelSize: theme.sizeSmall
                elide: Text.ElideRight
                width: Math.min(implicitWidth, Math.max(0, idRow.width - x))
                anchors.verticalCenter: parent.verticalCenter
            }
        }
        Text {   // wide: under the short ID. Compact: the last line, after the fact when there is one
            objectName: "matchNote"
            visible: c.matchOther
            y: c.compact ? line1.height + 2 + 16 + 2 + 16 + 2 + (c.extra !== "" ? 18 : 0) : line1.height + 2 + blurb.height + 2 + 20 + 2
            width: parent.width
            text: "Found in another description"
            elide: Text.ElideRight
            color: theme.textMuted
            font.pixelSize: theme.sizeSmall
        }
        Row {   // compact line 3: kind diamond, kind and author, short ID. Line 4 (only when there is a fact): the fact
            visible: c.compact
            y: line1.height + 2 + blurb.height + 2
            width: parent.width; height: 16
            spacing: theme.s2
            Mark { theme: c.theme; size: 10; variant: c.group.claimOnly ? "open" : "solid"; tone: theme.textMuted; anchors.verticalCenter: parent.verticalCenter }
            Text {
                text: c.kindText; textFormat: Text.PlainText; color: theme.textMuted; font.pixelSize: theme.sizeSmall; elide: Text.ElideRight
                width: Math.min(implicitWidth, parent.width - 10 - 2 * theme.s2 - idc.implicitWidth)
            }
            Text { id: idc; text: c.idText; color: theme.textFaint; font.family: theme.mono; font.pixelSize: theme.sizeSmall }
        }
        Text {
            visible: c.compact && c.extra !== ""
            y: line1.height + 2 + 16 + 2 + 16 + 2
            width: parent.width
            text: c.extra; elide: Text.ElideRight; font.pixelSize: theme.sizeSmall
            color: c.group.noProgram ? theme.info : theme.textMuted
        }
    }

    Rectangle { visible: !c.compact; x: theme.s3; width: parent.width - 2 * theme.s3; y: parent.height - 36; height: theme.hairline; color: theme.edge }
    Row {   // wide: kind and author, bottom left
        visible: !c.compact
        x: theme.s3; y: parent.height - 36; height: 36
        width: parent.width - 2 * theme.s3 - trust.width - theme.s3
        spacing: theme.s2
        Mark { theme: c.theme; size: 10; variant: c.group.claimOnly ? "open" : "solid"; tone: theme.textMuted; anchors.verticalCenter: parent.verticalCenter }
        Text {
            text: c.kindText; textFormat: Text.PlainText; color: theme.textMuted; font.pixelSize: theme.sizeSmall; elide: Text.ElideRight
            width: Math.min(implicitWidth, parent.width - 10 - theme.s2)
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    Item {   // the trust column: the mark, and its word unless the row is tight
        id: trust
        readonly property bool word: !c.tight && c.verdict !== ""
        width: c.verdict === "" ? 0 : word ? seal.implicitWidth : theme.sealSm
        height: c.compact ? 26 : 36
        x: c.width - width - (c.compact ? theme.s2 : theme.s3)
        y: c.compact ? theme.s2 : c.height - 36
        TrustSeal {
            id: seal
            visible: c.verdict !== ""
            theme: c.theme
            verdict: c.verdict === "" ? "unverified" : c.verdict
            neutral: c.fromCache
            size: theme.sealSm
            showLabel: trust.word
            label: c.verdictWord
            decorative: true
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    Rectangle {   // keyboard focus ring, inset so it stays inside the box
        objectName: "focusRing"
        visible: c.activeFocus && c.theme.keyNav
        anchors.fill: parent; anchors.margins: 1
        color: "transparent"; border.width: 2; border.color: theme.goldBright; radius: theme.radius
    }

    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: { c.forceActiveFocus(); c.activated(c.group.program) } }
}
