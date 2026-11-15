// The header: a thin 56 px band with the wordmark on the left and the three tabs on the right.
// Wide: "Program Registry" and the guilloche bleeding off the right edge. Below about 640 px: the wordmark shortens to
// "LEZ", the guilloche goes and the tabs take the rest of the row, so nothing overlaps at 360 px.
// The chevron band behind the wordmark is the quiet ground (opacity patternHeader); the tabs sit on a solid chip
// (DESIGN.md pattern rule 3: no pattern behind controls). Tabs are Tab-reachable and show Action's focus ring.
import QtQuick

Rectangle {
    id: h
    required property QtObject theme
    property string view: "registry"      // registry | settings | about
    signal picked(string view)
    // The full wordmark, the tabs and the guilloche clearance need about 600 px: shorten before they meet.
    readonly property bool compact: width < theme.compactWidth + theme.s8 + theme.s2

    height: theme.headerHeight
    color: theme.panel
    clip: true

    Image { anchors.fill: parent; source: theme.patternChevrons; fillMode: Image.Tile; opacity: theme.patternHeader }
    Image {   // wide only: it sits right of the tabs, never behind them
        visible: !h.compact
        source: theme.patternGuilloche
        width: 160; height: 160
        x: parent.width - 96; y: -52
        opacity: 0.8
    }
    Text {
        id: brand
        anchors { left: parent.left; leftMargin: h.compact ? theme.s4 : theme.s6; verticalCenter: parent.verticalCenter }
        text: h.compact ? "LEZ" : "Program Registry"
        color: theme.text
        font.family: theme.display
        font.pixelSize: theme.sizeBrand
        font.weight: Font.DemiBold
        Accessible.role: Accessible.StaticText
        Accessible.name: "Program Registry"
    }
    Rectangle {
        id: nav
        anchors { right: parent.right; rightMargin: h.compact ? theme.s2 : 112; verticalCenter: parent.verticalCenter }
        width: navRow.width + 2 * theme.s1
        height: theme.controlHeight + 2 * theme.s1
        color: theme.panel
        Row {
            id: navRow
            anchors.centerIn: parent
            Accessible.role: Accessible.PageTabList
            Accessible.name: "Sections"
            spacing: h.compact ? 0 : theme.s1
            Action { id: navRegistry; theme: h.theme; text: "Registry"; bordered: false; tab: true; active: h.view === "registry"; KeyNavigation.tab: navSettings; onTriggered: h.picked("registry") }
            Action { id: navSettings; theme: h.theme; text: "Settings"; bordered: false; tab: true; active: h.view === "settings"; KeyNavigation.tab: navAbout; KeyNavigation.backtab: navRegistry; onTriggered: h.picked("settings") }
            Action { id: navAbout; theme: h.theme; text: "About"; bordered: false; tab: true; active: h.view === "about"; KeyNavigation.backtab: navSettings; onTriggered: h.picked("about") }
        }
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
}
