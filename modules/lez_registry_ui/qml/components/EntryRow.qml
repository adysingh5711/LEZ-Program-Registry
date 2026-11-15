// One row of the registry list (56 px, two lines). From the left: a gold lozenge when the row is the open entry, the
// name and version, then author, short ID and a kind diamond (solid: deployer, outlined: third party; not a grade, C-7).
// Right: a fixed trust column that reads `row.verdict` (ADR-28):
//   - no `verdict` key (older core): no mark. A name this UI does not know: drawn as unverified, never as a match;
//   - a cache answer (`fromCache`): the mark in the neutral colour, no state colour, and the word says "on file" ("Match on file");
//   - the open entry's own verdict (`detailVerdict`, from the detail pane) wins for the selected row, but only on a deployer
//     row: the detail pane shows the deployer's entry, so a third-party row never takes its verdict (ADR-26).
// States stay apart: selected = rowSelected fill + gold lozenge; hover = no fill, an outline lozenge in textMuted where the gold one
// goes; keyboard focus = a 2 px ring. So a parked mouse never makes a second filled row: at most one row has a fill.
// Chain text (name, version, author) is PlainText.
import QtQuick

Item {
    id: r
    required property QtObject theme
    required property var row               // one entry of listEntries / searchEntries
    property bool selected: false            // this row is the open entry
    property bool focusRing: false           // the list has keyboard focus and this is its current row
    property bool trustColumn: true          // false when no row of the list carries a verdict: the column collapses
    property bool fromCache: false
    property string detailVerdict: ""        // the open entry's verdict, "" if not known
    property string idText: ""               // short program ID
    signal activated()

    readonly property bool compact: width < 420   // the word leaves the trust column; mark and accessible name stay
    readonly property bool hasVerdict: row.verdict !== undefined && row.verdict !== null
    readonly property string verdict: {
        if (!hasVerdict) return ""
        if (selected && detailVerdict !== "" && row.kind === "deployer") return detailVerdict   // the detail verdict is the deployer entry's: a third-party row keeps its own
        return theme.verdictNames.indexOf(row.verdict) >= 0 ? row.verdict : "unverified"
    }
    readonly property var words: ({
        "match": "Verified match", "mismatch": "Does not match", "stale": "Stale", "build-failed": "Build failed",
        "source-unavailable": "Source unavailable", "unverified": "Not verified"
    })
    // A cache answer is a record, not a read: the word says "on file" (nothing on file for an unverified row, so that stays).
    readonly property var wordsOnFile: ({
        "match": "Match on file", "mismatch": "Mismatch on file", "stale": "Stale on file", "build-failed": "Build failed on file",
        "source-unavailable": "Unavailable on file", "unverified": "Not verified"
    })
    readonly property string verdictWord: verdict === "" ? "" : (fromCache ? wordsOnFile : words)[verdict]
    readonly property string kindWord: row.kind === "deployer" ? "deployer entry" : "third-party entry"
    readonly property int trustWidth: !trustColumn ? 0 : compact ? theme.sealSm : fromCache ? 168 : 132

    height: theme.rowHeight
    Accessible.role: Accessible.ListItem
    Accessible.name: row.name + " " + row.version + " by " + row.author_label + ", " + kindWord
        + (verdictWord !== "" ? ", " + verdictWord + (fromCache ? ", from the local index, not live" : "") : "")
        + (row.no_program === true ? ", no program on chain" : "")
        + (selected ? ", open" : "")
    Accessible.selected: selected
    Accessible.onPressAction: activated()

    Rectangle {   // the one fill: the open row only
        objectName: "rowFill"
        anchors.fill: parent
        color: r.selected ? theme.rowSelected : "transparent"
    }
    Rectangle {   // lozenge marker: gold when the row is open in the detail pane, an outline on hover
        objectName: "rowLozenge"
        visible: r.selected || hover.hovered
        x: theme.s2; width: 8; height: 8
        anchors.verticalCenter: parent.verticalCenter
        rotation: 45
        color: r.selected ? theme.gold : "transparent"
        border.width: r.selected ? 0 : theme.hairline
        border.color: theme.textMuted
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: theme.s5 } height: 1; color: theme.edge }

    Item {   // line 1: name and version
        anchors { left: parent.left; leftMargin: theme.s5; top: parent.top; topMargin: 6; right: trust.left; rightMargin: theme.s3 }
        height: nm.height
        Text {
            id: nm
            text: r.row.name
            width: Math.min(implicitWidth, parent.width - ver.implicitWidth - theme.s2)
            elide: Text.ElideRight
            textFormat: Text.PlainText   // names come from the chain: never rich text
            color: theme.text
            font.family: theme.display
            font.pixelSize: theme.sizeH2
            font.weight: Font.DemiBold
            font.features: ["lnum"]   // lining figures: the display face's old-style digits read as letters in names like hello-e2e-1794725817
        }
        Text {
            id: ver
            x: nm.width + theme.s2
            y: nm.baselineOffset - baselineOffset
            text: r.row.version
            textFormat: Text.PlainText
            color: theme.textMuted
            font.family: theme.mono
            font.pixelSize: theme.sizeSmall
        }
    }
    Row {   // line 2: kind diamond, author, short ID
        anchors { left: parent.left; leftMargin: theme.s5; bottom: parent.bottom; bottomMargin: 7; right: trust.left; rightMargin: theme.s3 }
        spacing: theme.s2
        Mark { theme: r.theme; size: 10; variant: r.row.kind === "deployer" ? "solid" : "open"; tone: theme.textMuted; anchors.verticalCenter: parent.verticalCenter }
        Text { text: r.row.author_label; textFormat: Text.PlainText; color: theme.textMuted; font.pixelSize: theme.sizeSmall; elide: Text.ElideRight; width: Math.min(implicitWidth, 140) }
        Text { text: r.idText; color: theme.textFaint; font.family: theme.mono; font.pixelSize: theme.sizeSmall }
        Text { visible: r.row.no_program === true; text: "no program on chain"; color: theme.info; font.pixelSize: theme.sizeSmall }
    }

    Item {   // the fixed trust column
        id: trust
        anchors { right: parent.right; rightMargin: theme.s5; top: parent.top; bottom: parent.bottom }
        width: r.trustWidth
        TrustSeal {
            visible: r.verdict !== ""
            theme: r.theme
            verdict: r.verdict
            neutral: r.fromCache
            size: theme.sealSm
            showLabel: !r.compact
            label: r.verdictWord
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    Rectangle {   // keyboard focus ring, inset so it stays inside the row
        visible: r.focusRing
        anchors.fill: parent; anchors.margins: 2
        color: "transparent"; border.width: 2; border.color: theme.goldBright; radius: theme.radius
    }

    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: r.activated() }
}
