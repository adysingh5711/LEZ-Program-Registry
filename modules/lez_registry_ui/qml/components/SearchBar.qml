// The search box, shared by the store home and the results: one 36 px field with a placeholder that names the field it searches.
// `text` is the query as typed. Return and Down are signals; the page decides what they do (look up an ID, run the search, move into the list).
import QtQuick

Rectangle {
    id: box
    required property QtObject theme
    property string field: "name"
    property alias text: input.text
    property alias input: input
    signal submitted()
    signal down()
    height: theme.controlHeight
    radius: theme.radius
    color: theme.raised
    border.width: input.activeFocus ? 2 : 1
    border.color: input.activeFocus ? theme.goldBright : theme.edgeStrong
    TextInput {
        id: input
        anchors { fill: parent; leftMargin: box.theme.s3; rightMargin: box.theme.s3 }
        verticalAlignment: TextInput.AlignVCenter
        color: box.theme.text
        font.pixelSize: box.theme.sizeBody
        clip: true
        selectByMouse: true
        selectionColor: box.theme.gold
        selectedTextColor: box.theme.goldInk
        activeFocusOnTab: true
        Keys.onDownPressed: box.down()
        Keys.onReturnPressed: box.submitted()
        Accessible.name: "Search programs"
    }
    Text {
        anchors { fill: parent; leftMargin: box.theme.s3 }
        verticalAlignment: Text.AlignVCenter
        visible: input.text === ""
        text: "Search by " + box.field + ", or paste a program ID"
        color: box.theme.textFaint
        font.pixelSize: box.theme.sizeBody
    }
}
