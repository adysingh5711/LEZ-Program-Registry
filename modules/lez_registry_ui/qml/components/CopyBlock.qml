// A command in the data face with a copy button. Confirms in `ok` text for 2 s, no modal (DESIGN.md screen 5).
import QtQuick

Rectangle {
    id: c
    required property QtObject theme
    property string command
    property bool copied: false
    property bool primary: true          // one gold action per screen: a second block on a screen sets this false
    implicitHeight: Math.max(theme.controlHeight + 2 * theme.s2, cmd.implicitHeight + 2 * theme.s3)
    radius: theme.radius
    color: theme.raised

    // The shown text breaks before each flag so no token is split mid-word; the copy button copies `command`, one line.
    TextEdit {
        id: copyBuf
        visible: false
        text: c.command
    }
    TextEdit {
        id: cmd
        anchors { left: parent.left; right: btn.left; verticalCenter: parent.verticalCenter; leftMargin: theme.s4; rightMargin: theme.s3 }
        text: c.command.replace(/ (--[a-z])/g, "\n  $1")
        readOnly: true
        textFormat: TextEdit.PlainText   // chain data is untrusted: never rich text (it could fetch images)
        selectByMouse: true
        wrapMode: TextEdit.Wrap
        color: theme.text
        font.family: theme.mono
        font.pixelSize: theme.sizeData
        selectionColor: theme.gold
        selectedTextColor: theme.goldInk
        Accessible.name: "Command " + c.command   // QML wrap: a token longer than the line is still cut by the layout
    }
    Action {
        id: btn
        theme: c.theme
        anchors { right: parent.right; verticalCenter: parent.verticalCenter; rightMargin: theme.s2 }
        text: c.copied ? "Copied" : "Copy command"
        primary: c.primary && !c.copied
        onTriggered: {
            copyBuf.selectAll(); copyBuf.copy(); copyBuf.deselect()
            c.copied = true
            timer.restart()
        }
    }
    Timer { id: timer; interval: 2000; onTriggered: c.copied = false }
}
