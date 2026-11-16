// What stands in for content while the chain is read, so a pane is never blank. Static: nothing loops, nothing shimmers.
//   kind "rows":   three hairline list rows with dashes where the name and the line below it will be.
//   kind "cards":  two shelves: a title dash, then the outlines of program cards at the card size (plates, or compact rows under compactWidth).
//   kind "detail": a name dash, two text dashes and the outline of the trust plate with the words inside.
// The dashes are drawn shapes, not text, so no screen reader sees them; the one line of words carries the meaning.
import QtQuick

Item {
    id: ph
    required property QtObject theme
    property string kind: "rows"
    property string line: "Reading the chain"
    Accessible.role: Accessible.StaticText
    Accessible.name: line

    component Dash: Rectangle { height: 2; color: theme.textFaint; opacity: 0.5 }

    Column {   // rows
        visible: ph.kind === "rows"
        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: theme.s5; rightMargin: theme.s5; topMargin: theme.s2 }
        Repeater {
            model: 3
            delegate: Item {
                required property int index
                width: parent.width
                height: theme.rowHeight
                Dash { x: 0; y: 20; width: [120, 176, 96][index] }
                Dash { x: 0; y: 38; width: [180, 140, 164][index]; opacity: 0.3 }
                Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
            }
        }
        Text { topPadding: theme.s3; text: ph.line; color: theme.textMuted; font.pixelSize: theme.sizeSmall }
    }

    Column {   // cards: the shelf titles show at once as dashes, the cards as hairline outlines with a dash for the name and the line below
        id: cds
        visible: ph.kind === "cards"
        readonly property bool compact: width < theme.compactWidth
        readonly property int cols: compact ? 1 : Math.max(1, Math.floor((width + theme.s3) / (theme.cardMinWidth + theme.s3)))
        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: theme.s5; rightMargin: theme.s5; topMargin: theme.s4 }
        spacing: theme.s5
        Repeater {
            model: 2
            delegate: Column {
                width: cds.width
                spacing: theme.s3
                Dash { y: 0; width: 160 }
                Flow {
                    width: parent.width
                    spacing: cds.compact ? 0 : theme.s3
                    Repeater {
                        model: cds.compact ? 3 : cds.cols
                        delegate: Item {
                            required property int index
                            width: cds.compact ? cds.width : Math.floor((cds.width - (cds.cols - 1) * theme.s3) / cds.cols)
                            height: cds.compact ? 80 : theme.cardHeight
                            Rectangle {
                                anchors.fill: parent
                                color: "transparent"
                                radius: cds.compact ? 0 : theme.radius
                                border.width: cds.compact ? 0 : theme.hairline
                                border.color: theme.edge
                            }
                            Rectangle { visible: cds.compact; anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
                            Rectangle {   // where the program mark will be
                                x: cds.compact ? theme.s2 : theme.s3; y: cds.compact ? theme.s2 + 2 : theme.s3
                                width: cds.compact ? 40 : 48; height: width
                                color: "transparent"; radius: theme.radius; border.width: 1; border.color: theme.edge
                            }
                            Dash { x: (cds.compact ? theme.s2 : theme.s3) + (cds.compact ? 40 : 48) + theme.s3; y: cds.compact ? 22 : 24; width: [96, 128, 80][index % 3] }
                            Dash { x: (cds.compact ? theme.s2 : theme.s3) + (cds.compact ? 40 : 48) + theme.s3; y: cds.compact ? 40 : 46; width: [140, 104, 120][index % 3]; opacity: 0.3 }
                        }
                    }
                }
            }
        }
        Text { text: ph.line; color: theme.textMuted; font.pixelSize: theme.sizeSmall }
    }

    Column {   // detail: the same x, width and top as the entry page body, so the layout does not jump
        id: det
        visible: ph.kind === "detail"
        x: Math.max(theme.s5, (ph.width - width) / 2)
        y: theme.s6
        width: Math.min(theme.contentMax, ph.width - 2 * theme.s5)
        spacing: theme.s4
        Item { width: parent.width; height: 40; Dash { y: 19; width: Math.min(200, parent.width) } }
        Column {
            width: parent.width
            spacing: theme.s3
            Dash { width: Math.min(parent.width, 560); opacity: 0.3 }
            Dash { width: Math.min(parent.width, 420); opacity: 0.3 }
        }
        Rectangle {
            width: parent.width
            height: 200
            color: theme.plate
            radius: theme.radius
            border.width: theme.hairline
            border.color: theme.edgeStrong
            Text { anchors.centerIn: parent; text: ph.line; color: theme.textMuted; font.pixelSize: theme.sizeBody }
        }
    }
}
