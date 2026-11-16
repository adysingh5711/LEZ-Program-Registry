// The tab bar of the entry page (tabs only from theme.compactWidth up; below it TabPane draws collapsible sections instead).
// Keyboard: Left and Right move to the next tab and open it, Home and End to the first and last, Enter and Space open the
// focused tab. Each tab is a PageTab with `selected` for a screen reader. The tabs wrap to a second line rather than scroll.
import QtQuick

Item {
    id: dt
    required property QtObject theme
    property var model: []               // [{ id, title, count }]
    property string current: ""
    signal picked(string id)
    implicitHeight: flow.height + theme.hairline
    height: implicitHeight
    Accessible.role: Accessible.PageTabList
    Accessible.name: "Entry details"

    function go(i) {
        var n = model.length
        if (n === 0) return
        i = (i + n) % n
        rep.itemAt(i).forceActiveFocus()   // first: Qt will not drop the Tab stop of the tab that still holds the focus
        picked(model[i].id)
    }

    Flow {
        id: flow
        width: parent.width
        Repeater {
            id: rep
            model: dt.model
            delegate: Item {
                id: t
                required property var modelData
                required property int index
                readonly property bool on: modelData.id === dt.current
                readonly property string label: modelData.title + (modelData.count ? " " + modelData.count : "")
                width: lab.implicitWidth + 2 * dt.theme.s3
                height: dt.theme.controlHeight
                activeFocusOnTab: on   // one Tab stop for the bar: the open tab. Left, Right, Home and End move between the tabs (a roving stop)
                Accessible.role: Accessible.PageTab
                Accessible.name: t.label
                Accessible.selected: on
                Accessible.onPressAction: dt.picked(modelData.id)
                Keys.onReturnPressed: dt.picked(modelData.id)
                Keys.onSpacePressed: dt.picked(modelData.id)
                Keys.onRightPressed: dt.go(index + 1)
                Keys.onLeftPressed: dt.go(index - 1)
                Keys.onPressed: function (e) {
                    if (e.key === Qt.Key_Home) { dt.go(0); e.accepted = true }
                    else if (e.key === Qt.Key_End) { dt.go(dt.model.length - 1); e.accepted = true }
                }
                Text {
                    id: lab
                    anchors.centerIn: parent
                    text: t.label
                    color: t.on ? dt.theme.text : hover.hovered ? dt.theme.text : dt.theme.textMuted
                    font.pixelSize: dt.theme.sizeBody
                }
                Rectangle {   // the open tab: a 2 px gold underline, over the hairline
                    visible: t.on
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: dt.theme.s3; rightMargin: dt.theme.s3 }
                    height: 2; color: dt.theme.gold
                }
                Rectangle {
                    visible: t.activeFocus && dt.theme.keyNav
                    anchors.fill: parent; anchors.margins: 2
                    color: "transparent"; border.width: 2; border.color: dt.theme.goldBright; radius: dt.theme.radius
                }
                HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { t.forceActiveFocus(); dt.picked(modelData.id) } }
            }
        }
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: dt.theme.hairline; color: dt.theme.edge; z: -1 }
}
