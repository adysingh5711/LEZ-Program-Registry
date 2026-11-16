// The store home (ADR-30): what the registry holds, as facts and shelves. No hero, no carousel, nothing ranked, no editor's pick.
// From the top: a quiet ledger strip (counts taken from the loaded rows: each one can be recomputed), then the shelves of Store.js in
// their fixed order (each prints its own rule), then tiles for the known tags, then one honest sentence. It draws only; the page
// above it owns the rows, the filters and the loading. `rows` are the entry rows as the core sent them, `groups` is Store.group(rows).
import QtQuick
import "components"
import "Store.js" as Store

Column {
    id: h
    required property QtObject theme
    property var rows: []
    property var groups: []
    property var icons: null                 // an IconLoader, or null: every card draws its program mark
    property bool fromCache: false           // a cache answer: the verdict words say "on file" (ADR-28)
    property string selectedProgram: ""
    signal opened(string program)
    signal seeAll(string shelfId)
    signal tagPicked(string tag)

    readonly property var facts: Store.ledger(rows)
    readonly property var shelves: Store.shelves(groups, fromCache)
    readonly property var tiles: Store.tagTiles(groups)
    readonly property bool compact: width < theme.compactWidth
    readonly property var cells: {
        var f = facts, c = [
            { n: f.programs, text: f.programs === 1 ? "program" : "programs" },
            { n: f.entries, text: f.entries === 1 ? "entry" : "entries" },
            { n: f.withIdl, text: f.withIdl === 1 ? "has an interface" : "have an interface" },
            { n: f.archived, text: f.archived === 1 ? "has its source archived" : "have their source archived" }]
        if (f.verified !== null) c.push({ n: f.verified, text: fromCache ? "matched on file" : "verified on this machine" })
        return c
    }
    spacing: theme.s6

    Column {   // the ledger strip: a hairline above (the first shelf's ornament closes it below), a count and its words in each cell
        id: ledger
        width: parent.width
        spacing: theme.s3
        Accessible.role: Accessible.Grouping
        Accessible.name: "What the registry holds"
        Rectangle { width: parent.width; height: theme.hairline; color: theme.edge }
        Flow {
            id: cellFlow
            width: parent.width
            readonly property int cols: h.compact ? 2 : width >= 900 ? h.cells.length : 3
            Repeater {
                model: h.cells
                delegate: Item {
                    required property var modelData
                    width: Math.floor(cellFlow.width / cellFlow.cols)
                    height: Math.max(num.implicitHeight, wording.implicitHeight) + theme.s2
                    Accessible.role: Accessible.StaticText
                    Accessible.name: modelData.n + " " + modelData.text
                    Text {
                        id: num
                        text: modelData.n
                        color: theme.text
                        font.family: theme.mono; font.pixelSize: theme.sizeBody
                    }
                    Text {
                        id: wording
                        x: num.implicitWidth + theme.s2
                        width: parent.width - x - theme.s2
                        text: modelData.text
                        color: theme.textMuted
                        font.pixelSize: theme.sizeSmall
                        wrapMode: Text.Wrap
                        y: num.baselineOffset - baselineOffset
                    }
                }
            }
        }
    }

    Repeater {
        model: h.shelves
        Shelf {
            required property var modelData
            theme: h.theme; shelf: modelData; icons: h.icons; fromCache: h.fromCache; width: h.width
            selectedProgram: h.selectedProgram
            onOpened: function (program) { h.opened(program) }
            onSeeAll: function (id) { h.seeAll(id) }
        }
    }

    Column {   // the tag tiles: the known tags that at least one program's face carries, then "Other"
        visible: h.tiles.length > 0
        Accessible.role: Accessible.Grouping
        Accessible.name: "By tag, " + h.tiles.length + (h.tiles.length === 1 ? " tag" : " tags")
        width: parent.width
        spacing: theme.s3
        SectionTitle { theme: h.theme; width: parent.width; text: "By tag"; count: String(h.tiles.length); ground: h.theme.page }
        Text {
            width: parent.width
            text: "Authors write the tags. A tile groups the ones on a fixed list of known tags."
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            color: theme.textMuted
            font.pixelSize: theme.sizeSmall
        }
        Flow {
            id: tileFlow
            width: parent.width
            spacing: theme.s3
            readonly property int cols: Math.max(1, Math.floor((width + theme.s3) / (170 + theme.s3)))
            Repeater {
                model: h.tiles
                delegate: Item {
                    id: tile
                    required property var modelData
                    width: Math.floor((tileFlow.width - (tileFlow.cols - 1) * theme.s3) / tileFlow.cols)
                    height: 64
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.title + ", " + modelData.count + (modelData.count === 1 ? " program" : " programs")
                    Accessible.onPressAction: h.tagPicked(modelData.tag)
                    Keys.onReturnPressed: h.tagPicked(modelData.tag)
                    Keys.onEnterPressed: h.tagPicked(modelData.tag)
                    Keys.onSpacePressed: h.tagPicked(modelData.tag)
                    Rectangle {
                        anchors.fill: parent
                        radius: theme.radius
                        color: "transparent"
                        border.width: theme.hairline
                        border.color: tileHover.hovered ? theme.edgeStrong : theme.edge
                    }
                    Column {
                        x: theme.s3; y: theme.s3
                        width: parent.width - 2 * theme.s3
                        spacing: 2
                        Text { width: parent.width; text: tile.modelData.title; textFormat: Text.PlainText; elide: Text.ElideRight; color: theme.text; font.pixelSize: theme.sizeBody }
                        Text { text: tile.modelData.count + (tile.modelData.count === 1 ? " program" : " programs"); color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeSmall }
                    }
                    Rectangle {
                        visible: tile.activeFocus && h.theme.keyNav
                        anchors.fill: parent; anchors.margins: 1
                        color: "transparent"; border.width: 2; border.color: theme.goldBright; radius: theme.radius
                    }
                    HoverHandler { id: tileHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: { tile.forceActiveFocus(); h.tagPicked(tile.modelData.tag) } }
                }
            }
        }
    }

    Text {   // the one sentence that says what a card is
        width: parent.width
        text: "Anyone can describe any program. A card says who wrote the description. A verdict covers this machine only."
        wrapMode: Text.Wrap
        color: theme.textFaint
        font.pixelSize: theme.sizeSmall
    }
}
