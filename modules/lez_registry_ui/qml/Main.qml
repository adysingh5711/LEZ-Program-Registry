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

    Header {
        id: header
        theme: root.tokens
        view: root.view
        anchors { left: parent.left; right: parent.right; top: parent.top }
        onPicked: function (v) { root.view = v }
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
        onOpenSettings: root.view = "settings"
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
        onOpenSettings: root.view = "settings"
    }
    SettingsPage {
        theme: root.tokens
        core: root.call
        visible: root.view === "settings"
        // A saved config can change the sequencer or the registry: what the registry view shows is then out of date.
        onSavedChanged: if (saved !== "") { search.load(); if (root.selected !== "") detail.load() }
        anchors { left: parent.left; right: parent.right; top: header.bottom; bottom: parent.bottom }
    }
    AboutPage {
        theme: root.tokens
        visible: root.view === "about"
        anchors { left: parent.left; right: parent.right; top: header.bottom; bottom: parent.bottom }
    }
}
