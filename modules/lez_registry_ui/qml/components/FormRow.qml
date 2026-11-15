// One settings row: a muted label on the left, the control(s) you put inside on the right, a hairline below.
// `note` is a plain line under the control (a default, or "Not set"); below compactWidth the label stacks above the control.
import QtQuick

Item {
    id: r
    required property QtObject theme
    property string label
    property string note
    default property alias content: slot.data
    readonly property bool compact: width < theme.compactWidth
    readonly property int labelW: compact ? width : 200
    width: parent ? parent.width : 0
    implicitHeight: (compact ? lab.height + theme.s1 : 0) + Math.max(theme.controlHeight, slot.childrenRect.height)
        + (noteText.visible ? noteText.height + theme.s1 : 0) + 2 * theme.s2

    Text {
        id: lab
        x: 0
        y: r.theme.s2 + (r.compact ? 0 : (r.theme.controlHeight - implicitHeight) / 2)
        width: r.labelW
        text: r.label
        color: r.theme.textMuted
        font.pixelSize: r.theme.sizeBody
    }
    Item {
        id: slot
        x: r.compact ? 0 : 216
        y: r.theme.s2 + (r.compact ? lab.height + r.theme.s1 : 0)
        width: r.width - x
        height: childrenRect.height
    }
    Text {
        id: noteText
        visible: r.note !== ""
        x: slot.x
        y: slot.y + Math.max(r.theme.controlHeight, slot.height) + r.theme.s1
        width: slot.width
        text: r.note
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: r.theme.textMuted
        font.pixelSize: r.theme.sizeSmall
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: r.theme.edge }
}
