// LEZ Program Registry view. QML-only: every call to the Core Module goes through call() below.
// Screens: SearchPage and EntryPage (the registry view), SettingsPage and AboutPage, switched from the header.
import QtQuick
import "components"

Item {
    id: root
    // Test hook: a function (method, args, done) that stands in for the core. Null in the host.
    property var mock: null

    // The ONE place that talks to lez_registry (ADR-14). Args are one JSON object as text.
    // Async so a slow core call never freezes the UI; a host without callModuleAsync gets the blocking call.
    // `done(reply)` runs once: the decoded JSON value, or an "error: ..." string.
    function call(method, args, done) {
        // qmllint disable unqualified
        // `logos` is injected by the C++ host at runtime; it has no static QML type.
        var wire = [JSON.stringify(args || {})]
        if (mock) mock(method, args || {}, done)
        else if (typeof logos === "undefined" || !logos.callModule)
            done("error: no logos bridge (run inside Basecamp or logos-standalone-app)")
        else if (logos.callModuleAsync)
            logos.callModuleAsync("lez_registry", method, wire, function (raw) { done(decode(raw)) })
        else
            done(decode(logos.callModule("lez_registry", method, wire)))
        // qmllint enable unqualified
    }
    // Replies are JSON text, sometimes double-encoded by the bridge. Core errors start with "error: ".
    function decode(v) {
        if (typeof v === "string" && v.indexOf("error:") === 0) return v
        try { v = JSON.parse(v) } catch (e) {}
        if (typeof v === "string") { try { v = JSON.parse(v) } catch (e) {} }
        if (v && typeof v.error === "string") return "error: " + v.error + (v.message ? ": " + v.message : "")
        return v
    }

    Theme { id: theme }
    readonly property Theme tokens: theme   // children take `theme: root.tokens` (a child's own `theme` property shadows the id)

    property string selected: ""          // program ID open in the detail pane
    property string view: "registry"      // registry | settings | about
    readonly property bool registry: view === "registry"
    readonly property bool split: width >= theme.splitWidth

    Rectangle { anchors.fill: parent; color: theme.page }

    // Header band: chevrons behind the title, the guilloche bleeding off the right edge (DESIGN.md pattern rules).
    Rectangle {
        id: header
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 96
        color: theme.panel
        clip: true
        Image { anchors.fill: parent; source: theme.patternChevrons; fillMode: Image.Tile; opacity: theme.patternHeader }
        Image {
            source: theme.patternGuilloche
            width: 240; height: 240
            x: parent.width - 150; y: -72
            opacity: 0.8
        }
        Text {
            anchors { left: parent.left; leftMargin: theme.s6; verticalCenter: parent.verticalCenter }
            text: "Program Registry"
            color: theme.text
            font.family: theme.display
            font.pixelSize: theme.sizeHero
            font.weight: Font.DemiBold
        }
        // Navigation sits on a solid panel chip: no pattern behind text (DESIGN.md pattern rule 3).
        Rectangle {
            id: nav
            anchors { right: parent.right; rightMargin: 168; verticalCenter: parent.verticalCenter }
            width: navRow.width + 2 * theme.s2
            height: theme.controlHeight + 2 * theme.s2
            color: theme.panel
            Row {
                id: navRow
                anchors.centerIn: parent
                spacing: theme.s1
                Action { id: navRegistry; theme: root.tokens; text: "Registry"; bordered: false; active: root.view === "registry"; KeyNavigation.tab: navSettings; onTriggered: root.view = "registry" }
                Action { id: navSettings; theme: root.tokens; text: "Settings"; bordered: false; active: root.view === "settings"; KeyNavigation.tab: navAbout; onTriggered: root.view = "settings" }
                Action { id: navAbout; theme: root.tokens; text: "About"; bordered: false; active: root.view === "about"; onTriggered: root.view = "about" }
            }
        }
        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
    }

    SearchPage {
        id: search
        theme: root.tokens
        core: root.call
        selected: root.selected
        detailVerdict: detail.trust
        visible: root.registry && (root.split || root.selected === "")
        anchors { left: parent.left; top: header.bottom; bottom: parent.bottom }
        width: root.split ? Math.round(parent.width * 0.4) : parent.width
        onOpened: function (program) { root.selected = program }
    }
    Rectangle { visible: root.registry && root.split; x: search.width; y: header.height; width: 1; height: parent.height - header.height; color: theme.edge }
    EntryPage {
        id: detail
        theme: root.tokens
        core: root.call
        program: root.selected
        showBack: !root.split
        visible: root.registry && (root.split || root.selected !== "")
        anchors { left: root.split ? search.right : parent.left; right: parent.right; top: header.bottom; bottom: parent.bottom; leftMargin: root.split ? 1 : 0 }
        onBack: root.selected = ""
    }
    SettingsPage {
        theme: root.tokens
        core: root.call
        visible: root.view === "settings"
        anchors { left: parent.left; right: parent.right; top: header.bottom; bottom: parent.bottom }
    }
    AboutPage {
        theme: root.tokens
        visible: root.view === "about"
        anchors { left: parent.left; right: parent.right; top: header.bottom; bottom: parent.bottom }
    }
}
