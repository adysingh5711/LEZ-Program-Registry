// LEZ Program Registry view. QML-only: every call to the Core Module goes through call() below.
// Screens: SearchPage (the store home, the results as cards or the table) and EntryPage (the registry view), SettingsPage and AboutPage,
// switched from the header.
import QtQuick
import "components"
import "Icons.js" as Icons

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
        if (mock) mock(method, args || {}, function (r) { done(clean(r)) })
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
        return clean(v)
    }
    // Chain text is the author's: every string of a reply loses its control characters and the characters that reorder text
    // (Icons.plain), here, once, so no screen can draw "<i>‮lebal</i>" as "<i></i>label" (seen in Basecamp).
    // A one-line field also loses its line breaks: Qt draws a "\n" as a second line even in an elided Text, so an author label
    // "Bob\nDeployer entry" would print a kind line of its own under "Claim by Bob". Only a description keeps its lines.
    readonly property var oneLine: ({ name: true, version: true, author_label: true, tags: true, label: true, text: true, commit: true, builder: true, url: true, host: true })
    function clean(v, line) {
        if (typeof v === "string") { v = Icons.plain(v); return line ? v.replace(/\n/g, " ") : v }
        if (v && typeof v === "object") for (var k in v) v[k] = clean(v[k], Array.isArray(v) ? line : oneLine[k] === true)
        return v
    }

    Theme { id: theme }
    readonly property Theme tokens: theme   // children take `theme: root.tokens` (a child's own `theme` property shadows the id)

    property string selected: ""          // program ID open in the detail pane
    property string view: "registry"      // registry | settings | about
    readonly property bool registry: view === "registry"
    readonly property bool split: width >= theme.splitWidth
    // The detail pane: with a program open, or (the table, wide) always, as before. The store home and the cards use the whole width until a program is open;
    // then the detail takes the whole width too (Back returns to the cards where they were), so its facts column has room from a 880 px panel. Only the table
    // keeps its list beside the entry, from a 1000 px panel.
    readonly property bool detailShown: registry && (selected !== "" || (split && search.mode === "table"))
    readonly property bool sideBySide: split && detailShown && search.mode === "table"

    // A focus ring shows after keyboard use and not after a pointer press (Theme.keyNav). Nothing here accepts an event or moves focus.
    // Qt hands a Tab press to the window's focus chain and never to the parents of the focused item, so Tab is seen as a focus change that no
    // pointer press just caused. Other keys that no item accepts (arrows, "/", Esc) reach this handler.
    Keys.onPressed: function (ev) { theme.keyNav = true; ev.accepted = false }
    PointHandler { acceptedButtons: Qt.AllButtons; onActiveChanged: { theme.keyNav = false; pointerRecent.restart() } }
    property Item focusSeen: null
    Timer { id: pointerRecent; interval: 250 }   // a click moves focus on its release (TapHandler): within this time a focus change is the pointer's
    Connections {
        target: root.Window.window
        ignoreUnknownSignals: true
        // The window losing and getting back the focus (another app in front, then this one again) is no keyboard use: the focus
        // goes to null and back to the same item. Only a move to another item counts (seen in Basecamp: a ring after an app switch).
        function onActiveFocusItemChanged() {
            var it = root.Window.window.activeFocusItem
            if (it === null || it === focusSeen) return
            focusSeen = it
            if (!pointerRecent.running) theme.keyNav = true
        }
    }

    Rectangle { anchors.fill: parent; color: theme.page }

    Header {
        id: header
        theme: root.tokens
        view: root.view
        anchors { left: parent.left; right: parent.right; top: parent.top }
        onPicked: function (v) { root.view = v }
    }

    // The author icons (ADR-29): ONE queue for the whole app, here, so it outlives the cards that ask for icons and nothing is asked twice.
    IconLoader { id: iconLoader; core: root.call }

    SearchPage {
        id: search
        theme: root.tokens
        core: root.call
        icons: iconLoader
        selected: root.selected
        detailVerdict: detail.trust
        visible: root.registry && (root.selected === "" || root.sideBySide)   // hidden, not destroyed, while a card's entry is open: Back finds the page as it was
        anchors { left: parent.left; top: header.bottom; bottom: parent.bottom }
        width: root.sideBySide ? Math.round(parent.width * 0.4) : parent.width
        // The entry replaces the cards: it takes the focus the hidden card drops, so Esc and Tab work there (seen in Basecamp: Esc did nothing).
        onOpened: function (program) { root.selected = program; if (!root.sideBySide) detail.forceActiveFocus() }
        onOpenSettings: root.view = "settings"
    }
    Rectangle { visible: root.sideBySide; x: search.width; y: header.height; width: 1; height: parent.height - header.height; color: theme.edge }
    EntryPage {
        id: detail
        theme: root.tokens
        core: root.call
        icons: iconLoader
        program: root.selected
        showBack: !root.sideBySide   // the table keeps its list beside the entry; everywhere else the entry replaces the list and Back closes it
        visible: root.detailShown
        anchors { left: root.sideBySide ? search.right : parent.left; right: parent.right; top: header.bottom; bottom: parent.bottom; leftMargin: root.sideBySide ? 1 : 0 }
        onBack: { var was = root.selected; root.selected = ""; Qt.callLater(function () { search.focusProgram(was) }) }   // focus returns to the card or row that opened the entry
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
