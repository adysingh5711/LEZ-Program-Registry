// A 32 px copy button drawn as two overlapping sheets (a tick for 2 s after a copy) with the word "Copied" on its left,
// for IDs, hashes and the IDL. The width is fixed (the note's room is always reserved) so a copy never reflows its row.
// Copies `payload` as one line. Keyboard: Tab, then Enter or Space; the focus ring is Action's (2 px goldBright).
import QtQuick

Item {
    id: b
    required property QtObject theme
    property string payload              // the text put on the clipboard
    property string what                 // what it is, for the accessible name: "Program ID"
    property bool copied: false
    property bool noteRight: false       // the note sits right of the icon (when the button follows a control) instead of left
    readonly property int hit: 32
    function copy() {
        buf.selectAll(); buf.copy(); buf.deselect()
        copied = true
        timer.restart()
    }
    implicitWidth: hit + theme.s2 + note.implicitWidth
    implicitHeight: hit
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: copied ? "Copied " + what : "Copy " + what
    Accessible.onPressAction: copy()
    Keys.onReturnPressed: copy()
    Keys.onSpacePressed: copy()

    TextEdit { id: buf; visible: false; text: b.payload }
    Timer { id: timer; interval: 2000; onTriggered: b.copied = false }

    Text {   // left of the icon: it ends where the icon begins
        id: note
        x: b.noteRight ? box.width + theme.s2 : 0
        anchors.verticalCenter: parent.verticalCenter
        text: "Copied"
        visible: b.copied
        color: theme.ok
        font.pixelSize: theme.sizeSmall
    }
    Item {
        id: box
        x: b.noteRight ? 0 : b.width - width
        anchors.verticalCenter: parent.verticalCenter
        width: b.hit; height: b.hit
        Rectangle { anchors.fill: parent; radius: theme.radius; color: hover.hovered ? theme.raised : "transparent" }
        Canvas {
            id: icon
            anchors.centerIn: parent
            width: 16; height: 16
            readonly property color tone: b.copied ? b.theme.ok : hover.hovered || b.activeFocus ? b.theme.text : b.theme.textMuted
            onToneChanged: requestPaint()
            Connections { target: b; function onCopiedChanged() { icon.requestPaint() } }
            onPaint: {
                var c = getContext("2d")
                c.reset()
                c.strokeStyle = tone
                c.lineWidth = 1.5
                c.lineJoin = "miter"
                c.beginPath()
                if (b.copied) { c.moveTo(2, 8.5); c.lineTo(6.5, 13); c.lineTo(14, 3.5) }
                else {
                    c.rect(1.75, 5.75, 8.5, 8.5)                                  // front sheet
                    c.moveTo(5.5, 5.75); c.lineTo(5.5, 1.75); c.lineTo(14.25, 1.75); c.lineTo(14.25, 10.5); c.lineTo(10.25, 10.5)   // back sheet
                }
                c.stroke()
            }
        }
        Rectangle {   // keyboard focus ring
            visible: b.activeFocus && b.theme.keyNav
            anchors.fill: parent; anchors.margins: -2
            radius: theme.radius + 2
            color: "transparent"; border.width: 2; border.color: theme.goldBright
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: { b.forceActiveFocus(); b.copy() } }
    }
}
