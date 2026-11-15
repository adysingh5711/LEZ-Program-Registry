// A toggle filter, 28 px high. Off: outlined, muted word (hover: a stronger outline, never a fill). On: `text` colour, the
// raised fill and a small cross that says "press to remove". No diamond: the diamond is for kind, verdict and selection.
// Not gold: gold is for the one primary action and the open row. Space or Return toggles.
import QtQuick

Item {
    id: c
    required property QtObject theme
    property string text
    property bool on: false
    signal toggled()
    activeFocusOnTab: true
    implicitHeight: 28
    implicitWidth: row.implicitWidth + 2 * theme.s3
    Accessible.role: Accessible.CheckBox
    Accessible.name: text
    Accessible.checked: on
    Accessible.onToggleAction: toggled()
    Accessible.onPressAction: toggled()
    Keys.onReturnPressed: toggled()
    Keys.onSpacePressed: toggled()

    Rectangle {
        anchors.fill: parent
        radius: theme.radius
        color: c.on ? theme.rowSelected : "transparent"   // the one filled state is "on": hover only strengthens the outline
        border.width: 1
        border.color: c.on ? theme.text : hover.hovered ? theme.textMuted : theme.edgeStrong
    }
    Row {
        id: row
        anchors.centerIn: parent
        spacing: theme.s2
        Mark { theme: c.theme; size: 10; variant: c.on ? "solid" : "open"; tone: c.on ? c.theme.text : c.theme.textMuted; anchors.verticalCenter: parent.verticalCenter }
        Text { text: c.text; color: c.on ? c.theme.text : c.theme.textMuted; font.pixelSize: c.theme.sizeSmall; anchors.verticalCenter: parent.verticalCenter }
        Item {   // remove cross, drawn
            visible: c.on
            width: 8; height: 8
            anchors.verticalCenter: parent.verticalCenter
            Rectangle { anchors.centerIn: parent; width: 10; height: 1.5; rotation: 45; color: c.theme.textMuted }
            Rectangle { anchors.centerIn: parent; width: 10; height: 1.5; rotation: -45; color: c.theme.textMuted }
        }
    }
    Rectangle {   // focus ring, 2 px offset outside
        visible: c.activeFocus
        anchors.fill: parent
        anchors.margins: -4
        radius: theme.radius + 2
        color: "transparent"
        border.width: 2
        border.color: theme.goldBright
    }
    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: { c.forceActiveFocus(); c.toggled() } }
}
