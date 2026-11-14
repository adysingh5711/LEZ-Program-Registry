// Empty state: the lattice behind a title and one muted line (DESIGN.md pattern rule 3: nothing else on it).
import QtQuick

Item {
    id: e
    required property QtObject theme
    property string title
    property string line
    property color lineColor: theme.textMuted
    clip: true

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
    }
}
