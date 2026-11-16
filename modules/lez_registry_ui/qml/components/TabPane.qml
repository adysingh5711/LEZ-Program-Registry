// One section of the entry page. From theme.compactWidth up it is a tab panel: shown only while `current` is its `key`. Under that width
// (`stacked`) tabs do not fit and horizontal scroll is banned, so it is a collapsible section: a header button (serif title, chevron,
// expanded or collapsed for a screen reader) over the content. The content is declared once; only its visibility changes.
import QtQuick

Column {
    id: tp
    required property QtObject theme
    property string key
    property string title
    property string count: ""
    property bool stacked: false
    property string current: ""          // the open tab (not stacked)
    property bool open: false            // the section is expanded (stacked)
    default property alias content: slot.data
    signal toggled()
    readonly property bool shown: stacked ? open : current === key
    width: parent ? parent.width : 0
    visible: stacked || current === key

    Item {
        id: head
        objectName: "sectionHeader"
        visible: tp.stacked
        width: parent.width
        height: visible ? 52 : 0
        activeFocusOnTab: true   // (a hidden item is skipped by Tab anyway)
        Accessible.role: Accessible.Button
        Accessible.name: tp.title + (tp.count !== "" ? " " + tp.count : "") + (tp.open ? ", expanded" : ", collapsed")
        Accessible.onPressAction: tp.toggled()
        Keys.onReturnPressed: tp.toggled()
        Keys.onSpacePressed: tp.toggled()
        Rectangle { anchors { left: parent.left; right: parent.right; top: parent.top } height: tp.theme.hairline; color: tp.theme.edge }
        Row {
            anchors { left: parent.left; verticalCenter: parent.verticalCenter }
            spacing: tp.theme.s2
            Text {
                id: ttl
                text: tp.title
                color: tp.theme.text
                font.family: tp.theme.display; font.pixelSize: tp.theme.sizeH2; font.weight: Font.DemiBold
            }
            Text {
                visible: tp.count !== ""
                y: ttl.baselineOffset - baselineOffset
                text: tp.count
                color: tp.theme.textMuted; font.family: tp.theme.mono; font.pixelSize: tp.theme.sizeData
            }
        }
        Canvas {   // a chevron: down when open, right when closed
            id: chev
            anchors { right: parent.right; verticalCenter: parent.verticalCenter; rightMargin: tp.theme.s1 }
            width: 12; height: 12
            rotation: tp.open ? 0 : -90
            readonly property color tone: hover.hovered || head.activeFocus ? tp.theme.text : tp.theme.textMuted
            onToneChanged: requestPaint()
            onPaint: {
                var c = getContext("2d")
                c.reset()
                c.strokeStyle = tone; c.lineWidth = 1.5; c.lineJoin = "miter"
                c.beginPath(); c.moveTo(1.5, 3.5); c.lineTo(6, 8.5); c.lineTo(10.5, 3.5); c.stroke()
            }
        }
        Rectangle {   // keyboard focus ring, inset
            visible: head.activeFocus && tp.theme.keyNav
            anchors.fill: parent; anchors.margins: 2
            color: "transparent"; border.width: 2; border.color: tp.theme.goldBright; radius: tp.theme.radius
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: { head.forceActiveFocus(); tp.toggled() } }
    }

    Column {
        id: slot
        visible: tp.shown
        width: parent.width
        topPadding: tp.stacked ? tp.theme.s2 : tp.theme.s4
        bottomPadding: tp.theme.s4
        spacing: tp.theme.s3
    }
}
