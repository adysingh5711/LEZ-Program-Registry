// One settings row: a muted label on the left, the control(s) you put inside on the right, a hairline below.
import QtQuick

Item {
    id: r
    required property QtObject theme
    property string label
    default property alias content: slot.data
    width: parent ? parent.width : 0
    implicitHeight: Math.max(theme.controlHeight, slot.childrenRect.height) + 2 * theme.s2

    Text {
        x: 0
        y: r.theme.s2 + (r.theme.controlHeight - implicitHeight) / 2
        width: 200
        text: r.label
        color: r.theme.textMuted
        font.pixelSize: r.theme.sizeBody
    }
    Item {
        id: slot
        x: 216
        y: r.theme.s2
        width: r.width - 216
        height: childrenRect.height
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: r.theme.edge }
}
