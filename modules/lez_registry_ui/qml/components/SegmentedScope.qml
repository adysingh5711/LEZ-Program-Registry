// A small choice among a few words (default "Search in": which entry field the query matches; also Cards | Table). One hairline box, the chosen segment filled `raised` (hover: a 1 px underline, no fill). Deliberately
// unlike the top navigation (text with a gold underline). One tab stop; Left and Right move the choice, as in a radio group.
import QtQuick

Row {
    id: s
    required property QtObject theme
    property string label: "Search in"       // the word before the box, and the name of the group
    property var values: ["name", "author", "tag"]
    property string current: values[0]
    property var words: ({})                 // value -> the words drawn for it; a value with none is drawn with a capital ("name" is "Name")
    signal picked(string value)
    spacing: theme.s2
    activeFocusOnTab: true
    Accessible.role: Accessible.Grouping   // a group of the three radio buttons below, not a radio button that holds radio buttons
    Accessible.name: label
    Accessible.description: "Currently " + current
    Accessible.focusable: true

    function move(by) {
        var i = values.indexOf(current) + by
        if (i >= 0 && i < values.length) picked(values[i])
    }
    Keys.onLeftPressed: move(-1)
    Keys.onRightPressed: move(1)

    Text {
        anchors.verticalCenter: parent.verticalCenter
        text: s.label
        color: theme.textMuted
        font.pixelSize: theme.sizeSmall
    }
    Rectangle {
        height: 28
        width: segs.width + 2
        color: "transparent"
        radius: theme.radius
        border.width: 1
        border.color: theme.edgeStrong
        Row {
            id: segs
            x: 1; y: 1
            Repeater {
                model: s.values
                delegate: Item {
                    id: seg
                    required property string modelData
                    required property int index
                    readonly property bool on: s.current === modelData
                    width: lab.implicitWidth + 2 * s.theme.s3
                    height: 26
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: lab.text
                    Accessible.checked: on
                    Accessible.onPressAction: s.picked(modelData)
                    Rectangle { anchors.fill: parent; color: seg.on ? s.theme.rowSelected : "transparent" }   // the one fill is the chosen segment
                    Rectangle { visible: hover.hovered && !seg.on; anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: s.theme.s2; rightMargin: s.theme.s2; bottomMargin: 3 } height: 1; color: s.theme.textMuted }   // hover: an underline
                    Rectangle { visible: seg.index > 0; width: 1; height: parent.height; color: s.theme.edge }   // hairline between segments
                    Text {
                        id: lab
                        anchors.centerIn: parent
                        text: s.words[seg.modelData] || seg.modelData.charAt(0).toUpperCase() + seg.modelData.slice(1)
                        color: seg.on ? s.theme.text : s.theme.textMuted
                        font.pixelSize: s.theme.sizeBody
                    }
                    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: { s.forceActiveFocus(); s.picked(seg.modelData) } }
                }
            }
        }
        Rectangle {   // focus ring around the whole control, 2 px offset outside
            visible: s.activeFocus && s.theme.keyNav
            anchors.fill: parent
            anchors.margins: -4
            radius: theme.radius + 2
            color: "transparent"
            border.width: 2
            border.color: theme.goldBright
        }
    }
}
