// A 36 px text control with a keyboard focus ring (2 px goldBright, 2 px offset). `primary` is the gold fill.
import QtQuick

Item {
    id: a
    required property QtObject theme
    property string text
    property bool primary: false
    property bool active: false          // a toggle that is on: gold underline
    property bool bordered: true
    property bool link: false            // gold text, no box: navigation back
    property bool tab: false             // a header tab: exposed as a tab, and `active` is the current one
    property bool flat: false            // an inline text link: no side padding, so its text sits on the text edge of the line it ends
    signal triggered()
    activeFocusOnTab: true
    implicitHeight: theme.controlHeight
    implicitWidth: label.implicitWidth + (flat ? 0 : 2 * theme.s4)
    Accessible.role: tab ? Accessible.PageTab : Accessible.Button
    Accessible.name: text
    Accessible.selected: tab && active
    Accessible.onPressAction: triggered()
    Keys.onReturnPressed: triggered()
    Keys.onSpacePressed: triggered()

    Rectangle {
        anchors.fill: parent
        radius: theme.radius
        color: a.primary ? (hover.hovered ? theme.goldBright : theme.gold) : hover.hovered ? theme.raised : "transparent"
        border.width: a.primary || !a.bordered ? 0 : 1
        border.color: theme.edgeStrong
    }
    Text {
        id: label
        anchors.centerIn: parent
        text: a.text
        font.pixelSize: a.theme.sizeBody
        color: a.primary ? a.theme.goldInk : a.link ? (hover.hovered ? a.theme.goldBright : a.theme.gold) : a.active ? a.theme.text : a.theme.textMuted
    }
    Rectangle {   // active underline
        visible: a.active && !a.primary
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: theme.s4; rightMargin: theme.s4 }
        height: 2
        color: theme.gold
    }
    Rectangle {   // focus ring, offset 2 px outside
        objectName: "focusRing"
        visible: a.activeFocus && a.theme.keyNav
        anchors.fill: parent
        anchors.margins: -4
        radius: theme.radius + 2
        color: "transparent"
        border.width: 2
        border.color: theme.goldBright
    }
    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: { a.forceActiveFocus(); a.triggered() } }
}
