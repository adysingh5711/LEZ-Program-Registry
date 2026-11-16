// A 36 x 20 track, gold when on, with its text label beside it (DESIGN.md screen 6). Space or Return flips it.
import QtQuick

Item {
    id: t
    required property QtObject theme
    property string text
    property bool checked: false
    activeFocusOnTab: true
    implicitHeight: theme.controlHeight
    implicitWidth: 36 + theme.s3 + label.implicitWidth
    Accessible.role: Accessible.CheckBox
    Accessible.name: text
    Accessible.checked: checked
    Accessible.onToggleAction: checked = !checked
    Keys.onSpacePressed: checked = !checked
    Keys.onReturnPressed: checked = !checked

    Rectangle {
        id: track
        width: 36; height: 20
        anchors.verticalCenter: parent.verticalCenter
        radius: theme.radius
        color: t.checked ? theme.gold : theme.raised
        border.width: t.checked ? 0 : 1
        border.color: theme.edgeStrong
        Rectangle {
            width: 14; height: 14; radius: 1
            y: 3
            x: t.checked ? parent.width - width - 3 : 3
            color: t.checked ? theme.goldInk : theme.textMuted
            Behavior on x { NumberAnimation { duration: theme.motionFast } }
        }
    }
    Text {
        id: label
        anchors { left: track.right; leftMargin: theme.s3; verticalCenter: parent.verticalCenter }
        text: t.text
        color: theme.text
        font.pixelSize: theme.sizeBody
    }
    Rectangle {   // focus ring
        visible: t.activeFocus && t.theme.keyNav
        anchors.fill: parent
        anchors.margins: -2
        radius: theme.radius + 2
        color: "transparent"
        border.width: 2
        border.color: theme.goldBright
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: { t.forceActiveFocus(); t.checked = !t.checked } }
}
