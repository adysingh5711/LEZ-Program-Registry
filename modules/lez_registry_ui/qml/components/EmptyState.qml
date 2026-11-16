// Empty state: the lattice behind a title and one muted line (DESIGN.md pattern rule 3: nothing else on it), and when `command` is set a copy block with a solid fill under them.
import QtQuick

Item {
    id: e
    required property QtObject theme
    property string title
    property string line
    property color lineColor: theme.textMuted
    property string command: ""          // a command to copy under the line (the empty registry: how to fill it); nothing when empty
    property string actionText: ""       // one button under them (Clear filters, Refresh); nothing when empty
    property bool actionPrimary: true
    property string hint: ""             // one small muted line at the end: how a program gets here (writes go through the CLI)
    signal acted()
    clip: true
    Accessible.role: Accessible.StaticText
    Accessible.name: title + ". " + line + (hint !== "" ? " " + hint : "")

    Image {
        anchors.fill: parent
        source: e.theme.patternLattice
        fillMode: Image.Tile
        opacity: e.theme.patternEmpty
    }
    Column {
        anchors.centerIn: parent
        width: Math.min(parent.width - 2 * theme.s6, 560)
        spacing: theme.s3
        Text {
            width: parent.width
            text: e.title
            color: theme.text
            font.family: theme.display
            font.pixelSize: theme.sizeH1
            font.weight: Font.DemiBold
            wrapMode: Text.Wrap
            horizontalAlignment: Text.AlignHCenter
        }
        Text {
            width: parent.width
            text: e.line
            color: e.lineColor
            font.pixelSize: theme.sizeBody
            wrapMode: Text.Wrap
            horizontalAlignment: Text.AlignHCenter
        }
        CopyBlock { visible: e.command !== ""; theme: e.theme; width: parent.width; command: e.command }
        Action {
            visible: e.actionText !== ""
            anchors.horizontalCenter: parent.horizontalCenter
            theme: e.theme
            text: e.actionText
            primary: e.actionPrimary
            onTriggered: e.acted()
        }
        Text {
            visible: e.hint !== ""
            width: parent.width
            text: e.hint
            color: theme.textMuted
            font.pixelSize: theme.sizeSmall
            wrapMode: Text.Wrap
            horizontalAlignment: Text.AlignHCenter
        }
    }
}
