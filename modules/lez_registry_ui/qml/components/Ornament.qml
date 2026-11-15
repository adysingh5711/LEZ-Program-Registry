// Section-rule ornament (ADR-27): a 1 px hairline with one small lozenge at its centre, drawn here as line art (no
// raster, no fill pattern). It sits above a section title (SectionTitle.qml) and never behind text. The lozenge is a
// 6 px square turned 45 degrees (about 8 px point to point) with a gold outline; its inside takes `ground`, the surface
// it sits on, so the hairline stops at the lozenge.
import QtQuick

Item {
    id: o
    required property QtObject theme
    property color ground: theme.panel
    implicitHeight: 9
    Rectangle { anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: o.theme.hairline; color: o.theme.edge }
    Rectangle {
        anchors.centerIn: parent
        width: 6; height: 6
        rotation: 45
        antialiasing: true
        color: o.ground
        border.width: o.theme.hairline
        border.color: o.theme.gold
    }
}
