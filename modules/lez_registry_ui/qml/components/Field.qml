// One row of the definition list: a muted label and a selectable value (data face for IDs and hashes).
import QtQuick

Item {
    id: f
    required property QtObject theme
    property string label
    property string value
    property bool mono: false
    implicitHeight: Math.max(lab.implicitHeight, val.implicitHeight) + theme.s2 * 2
    width: parent ? parent.width : 0
    visible: value !== ""

    Text {
        id: lab
        x: 0; y: theme.s2
        width: 168
        text: f.label
        color: theme.textMuted
        font.pixelSize: theme.sizeBody
    }
    TextEdit {
        id: val
        x: 168 + theme.s4; y: theme.s2
        width: f.width - x
        text: f.value
        readOnly: true
        textFormat: TextEdit.PlainText   // chain data is untrusted: never rich text (it could fetch images)
        selectByMouse: true
        wrapMode: TextEdit.WrapAnywhere
        color: theme.text
        font.family: f.mono ? theme.mono : Qt.application.font.family
        font.pixelSize: f.mono ? theme.sizeData : theme.sizeBody
        selectionColor: theme.gold
        selectedTextColor: theme.goldInk
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
}
