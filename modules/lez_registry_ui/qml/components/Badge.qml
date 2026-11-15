// A status badge: 2 px radius, wash fill, 12 px mark + 12 px word, 24 px high (DESIGN.md). variant "none": the word alone
// (freshness and IDL badges: the diamond is for kind, verdict and selection only).
import QtQuick

Rectangle {
    id: b
    required property QtObject theme
    property string label
    property string variant: "open"
    property color tone: theme.textMuted
    property color wash: Qt.alpha(theme.textMuted, 0.14)
    implicitWidth: row.implicitWidth + 2 * theme.s2
    implicitHeight: 24
    radius: theme.radius
    color: wash
    Row {
        id: row
        anchors.centerIn: parent
        spacing: theme.s2 - 2
        Mark { visible: b.variant !== "none"; theme: b.theme; variant: b.variant; tone: b.tone; anchors.verticalCenter: parent.verticalCenter }
        Text { text: b.label; color: b.tone; font.pixelSize: b.theme.sizeSmall; anchors.verticalCenter: parent.verticalCenter }
    }
    Accessible.role: Accessible.StaticText
    Accessible.name: label
}
