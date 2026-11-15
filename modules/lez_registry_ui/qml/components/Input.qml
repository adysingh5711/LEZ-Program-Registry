// A single-line text field: raised fill, edgeStrong border, 2 px goldBright ring on focus (DESIGN.md).
// The placeholder is a hint, set italic in textHint; a value is upright in text. Pages that show a default say so in words too.
import QtQuick

Rectangle {
    id: i
    required property QtObject theme
    property alias text: field.text
    property string placeholder
    property string name              // accessible name
    property bool mono: false
    signal accepted()
    implicitHeight: theme.controlHeight
    radius: theme.radius
    color: theme.raised
    border.width: field.activeFocus ? 2 : 1
    border.color: field.activeFocus ? theme.goldBright : theme.edgeStrong

    function focusField() { field.forceActiveFocus() }
    TextInput {
        id: field
        anchors { fill: parent; leftMargin: theme.s3; rightMargin: theme.s3 }
        verticalAlignment: TextInput.AlignVCenter
        color: theme.text
        font.family: i.mono ? theme.mono : Qt.application.font.family
        font.pixelSize: i.mono ? theme.sizeData : theme.sizeBody
        clip: true
        selectByMouse: true
        selectionColor: theme.gold
        selectedTextColor: theme.goldInk
        onAccepted: i.accepted()
        Accessible.name: i.name
    }
    Text {
        anchors { fill: parent; leftMargin: theme.s3 }
        verticalAlignment: Text.AlignVCenter
        visible: field.text === ""
        text: i.placeholder
        color: theme.textHint            // italic: a hint is never mistaken for a typed value (which is upright ivory)
        font.italic: true
        font.pixelSize: theme.sizeBody
        elide: Text.ElideRight
    }
}
