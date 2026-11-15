// Smallest registry integration: a text field for a program ID and the Resolve.qml view below it.
// Resolve.qml sits next to this file because the module builder copies the qml/ directory, not just the entry file.
import QtQuick

Item {
    id: root
    // Test hook, forwarded to Resolve.qml. Null in the host.
    property var mock: null

    Rectangle { anchors.fill: parent; color: "#fafafa" }

    Column {
        anchors { fill: parent; margins: 16 }
        spacing: 12

        Text { text: "Program ID (base58)"; textFormat: Text.PlainText }

        Rectangle {
            width: parent.width; height: 36
            color: "white"; border.color: field.activeFocus ? "#555" : "#bbb"
            TextInput {
                id: field
                anchors { fill: parent; margins: 8 }
                clip: true
                selectByMouse: true
                // Resolve only on Enter, so a half-typed ID does not cost a call.
                onAccepted: view.program = text.trim()
            }
        }

        Resolve { id: view; width: parent.width; height: 240; mock: root.mock }
    }
}
