// The registry view: the store home, the results as program cards, and the table. Calls listEntries / searchEntries through the funnel
// in Main.qml (`core`). No ranking, no score. One state, shared by all three: the query, the scope, the chips, the loaded rows.
//   - Cards (default), nothing typed or chosen: the store home (StoreHome.qml: ledger strip, shelves, tag tiles).
//   - Cards, a query, a chip, "See all" of a shelf or a tag tile: the results, one card per program (Store.group), all of them.
//   - Table: today's list, one row per entry (EntryRow), with or without a query. The same filters apply.
// The Cards | Table choice is kept in memory only: a saved choice would need a new key in the core's config file (SettingsPage writes that
// file through the core), which is not a trivial change.
import QtQuick
import "components"
import "Store.js" as Store

Item {
    id: p
    required property Theme theme
    required property var core            // Main.qml's call(method, args, done)
    property string selected: ""          // program ID shown in the detail pane
    property var icons: null              // the IconLoader of Main.qml (created once there, so it outlives the cards), or null: program marks only
    property string detailVerdict: ""     // the open entry's verdict from the detail pane: it wins for the selected row
    signal opened(string program)
    signal openSettings()

    property string mode: "cards"         // cards | table (in memory: see the header)
    property string shelfId: ""           // "See all" of a shelf of the home: the results are that shelf
    property string tileTag: ""           // a tag tile of the home: the results are the programs with that known tag
    property string field: "name"         // which entry field the query matches
    property var entries: []              // the rows the last call answered: all of them, or the ones a query matched
    property var allRows: []              // the whole registry as last listed with no query: the faces of the cards of a search come from here
    property string sort: "newest"        // newest | name: the order of the cards and of the table rows
    property var source: "live"
    property bool loading: false
    property string error: ""
    property string refreshError: ""      // a Refresh that failed while rows were already listed: they stay, the count line says so
    property bool refreshing: false       // the running load is a Refresh (full: true)
    readonly property string query: bar.text.trim()
    readonly property bool looksLikeId: /^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(query)
    property int seq: 0                   // drops replies from an older request
    // The open entry's row: the deployer's row for that program ID (the detail shows that entry). A search by author or tag may
    // list only a third-party row of the program: then that row carries the marker, and it keeps its own verdict (EntryRow).
    readonly property int selectedRow: {
        var first = -1
        for (var i = 0; i < shown.length; i++) if (shown[i].program === selected) { if (shown[i].kind === "deployer") return i; if (first < 0) first = i }
        return first
    }
    // Older cores send no `verdict` on rows: then the trust column is not drawn at all and "Verified here" is not offered.
    readonly property bool hasVerdict: entries.some(function (e) { return e.verdict !== undefined && e.verdict !== null })
    // Filters work on the rows already loaded: no core call. "Verified here" is the row's own `verdict === "match"`.
    property bool deployerOnly: false
    property bool idlOnly: false
    property bool verifiedOnly: false
    readonly property bool verifiedActive: verifiedOnly && hasVerdict
    readonly property bool chosen: shelfId !== "" || tileTag !== ""
    readonly property bool filtered: deployerOnly || idlOnly || verifiedActive
    readonly property bool fromCache: typeof source === "object"
    readonly property var baseRows: entries.filter(function (e) {
        return (!deployerOnly || e.kind === "deployer") && (!idlOnly || !!e.idl_cid) && (!verifiedActive || e.verdict === "match")
    })
    // A search or a chip leaves the programs that have a matching row; each card keeps its face from the whole registry (Store.withFaces).
    readonly property var baseGroups: query !== "" || filtered ? Store.withFaces(baseRows, allRows) : Store.group(baseRows)
    // The shelf or the tag tile that "See all" or a tile chose, from the programs the chips leave. null when none is chosen or it is empty now.
    readonly property var picked: {
        var ps = shelfId !== "" ? Store.shelves(baseGroups, fromCache).filter(function (x) { return x.id === shelfId })
               : tileTag !== "" ? Store.tagTiles(baseGroups).filter(function (x) { return x.tag === tileTag }) : []
        return ps.length > 0 ? ps[0] : null
    }
    // one card each, in the order to draw: newest registered first (a chosen shelf keeps its own rule), or by name
    readonly property var groups: { var g = chosen ? (picked ? picked.groups : []) : baseGroups; return sort === "name" ? Store.sortGroups(g, "name") : g }
    readonly property var shown: {   // the rows behind them: what the table lists, in the order asked for
        if (!chosen) return Store.sortRows(baseRows, sort)
        var keep = {}
        groups.forEach(function (g) { keep[g.program] = true })
        return Store.sortRows(baseRows.filter(function (e) { return keep[e.program] === true }), sort)
    }
    // The store home: Cards mode with nothing typed and nothing chosen.
    readonly property bool browsing: mode === "cards" && query === "" && !filtered && !chosen
    // Focus is never dropped: an item that held it and goes away (the tile or "See all" that was pressed, the Clear link, a card of the results that
    // Esc closes) hands it on. The ring on the new item shows after keyboard use only (Theme.keyNav).
    function focusIn(root) { for (var q = p.Window.window ? p.Window.window.activeFocusItem : null; q; q = q.parent) if (q === root) return true; return false }
    function inStore() { return focusIn(store.contentItem) }
    function hadFocus() { return focusIn(p) }
    function rescueFocus() {
        Qt.callLater(function () {
            var w = p.Window.window, af = w ? w.activeFocusItem : null   // (Qt keeps the active focus on an item that was hidden)
            if (w && p.visible && (!af || af === w.contentItem || !af.visible)) { if (store.visible) { var c = firstCard(); if (c) { c.forceActiveFocus(); return } } bar.input.forceActiveFocus() }
        })
    }
    function clearAll() { var f = hadFocus(); bar.text = ""; deployerOnly = false; idlOnly = false; verifiedOnly = false; shelfId = ""; tileTag = ""; if (f) rescueFocus() }
    // The tile or the "See all" link that was pressed is gone once the results show: focus goes to the link back to the home.
    function showShelf(id) { var f = inStore(); tileTag = ""; shelfId = id; if (f) Qt.callLater(function () { allShelves.forceActiveFocus() }) }
    function showTag(tag) { var f = inStore(); shelfId = ""; tileTag = tag; if (f) Qt.callLater(function () { allShelves.forceActiveFocus() }) }
    function findCard(ok) {
        function find(it) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (c.visible && c.activeFocusOnTab === true && (c.group !== undefined || c.modelData !== undefined) && ok(c)) return c; var d = find(c); if (d) return d } return null }
        return find(store.contentItem)
    }
    function firstCard() { return findCard(function () { return true }) }
    // Back from an entry: the card (or the row) that opened it gets the focus again, else the first one, else the search box.
    function focusProgram(program) {
        if (!visible) return
        if (mode === "table") { list.forceActiveFocus(); return }
        var c = findCard(function (c) { return c.group !== undefined && c.group.program === program }) || firstCard()
        if (c) c.forceActiveFocus(); else bar.input.forceActiveFocus()
    }
    function focusContent() { if (mode === "table") list.forceActiveFocus(); else { var c = firstCard(); if (c) c.forceActiveFocus() } }
    // "/" jumps to the search field from anywhere in this page; Esc clears the query, then the filters, then a chosen shelf or tag.
    Keys.onPressed: function (ev) {
        if (ev.key === Qt.Key_Slash && !ev.modifiers) { bar.input.forceActiveFocus(); ev.accepted = true }
        else if (ev.key === Qt.Key_Escape && (query !== "" || filtered || chosen)) {
            var f = hadFocus()
            if (query !== "") bar.text = ""; else if (filtered) { deployerOnly = false; idlOnly = false; verifiedOnly = false } else { shelfId = ""; tileTag = "" }
            if (f) rescueFocus()
            ev.accepted = true
        }
    }

    // load(true) is Refresh: `full: true` reads every row from the chain (rows with no local record keep the name and version of
    // the first read otherwise, docs/integrate.md "List rows", ADR-28). A failed Refresh keeps the rows that are already listed.
    function loadAll(full) {   // the whole registry, kept beside a search so its cards have the right faces. Quiet: a failure leaves the faces of the matched rows
        var args = {}
        if (full === true) args.full = true
        core("listEntries", args, function (r) { if (typeof r !== "string") allRows = r.entries || [] })
    }
    function load(full) {
        var mine = ++seq, q = query
        var keep = full === true && entries.length > 0
        loading = true
        refreshing = full === true
        error = ""
        refreshError = ""
        var args = {}
        if (q !== "") args[field] = q
        if (full === true) args.full = true
        core(q === "" ? "listEntries" : "searchEntries", args, function (r) {
            if (mine !== seq) return
            loading = false
            refreshing = false
            if (typeof r === "string") { if (keep) refreshError = r.replace(/^error:\s*/, ""); else { error = r; entries = [] } return }
            // The core already puts deployer entries first; a stable sort keeps that true for any reply.
            var es = (r.entries || []).map(function (e, i) { return [e, i] })
            es.sort(function (a, b) { return ((a[0].kind === "deployer" ? 0 : 1) - (b[0].kind === "deployer" ? 0 : 1)) || a[1] - b[1] })
            entries = es.map(function (x) { return x[0] })
            source = r.source
            if (q === "") allRows = entries
            else if (full === true || allRows.length === 0) loadAll(full)
        })
    }
    function shortId(id) { return id.length > 14 ? id.slice(0, 6) + "…" + id.slice(-5) : id }
    Component.onCompleted: load()
    Timer { id: debounce; interval: 250; onTriggered: p.load() }

    readonly property int bodyMax: 1200                    // the store holds its measure on a very wide panel
    readonly property int bodyW: Math.min(bodyMax, width - 2 * theme.s5)
    readonly property int totalPrograms: Store.group(entries).length
    // The count line. Cards count programs, Table counts entries; the home has no count line (its ledger strip says it).
    readonly property string countText: {
        if (loading) return refreshing ? "Refreshing from the chain" : "Reading the chain"
        if (error !== "") return "The registry could not be read"
        if (refreshError !== "") return "Refresh failed, the earlier list is shown. " + refreshError.slice(0, 120) + (refreshError.length > 120 ? "…" : "")
        if (mode === "table") return (filtered || chosen ? shown.length + " of " + entries.length : entries.length) + (entries.length === 1 ? " entry" : " entries")
        if (browsing) return ""
        return (filtered || chosen ? groups.length + " of " + totalPrograms : groups.length) + (groups.length === 1 && !(filtered || chosen) ? " program" : " programs")
            + (shown.length !== groups.length ? " (" + shown.length + (shown.length === 1 ? " entry)" : " entries)") : "")
    }

    Column {
        id: top
        x: p.mode === "table" ? theme.s5 : Math.round((parent.width - width) / 2)
        y: theme.s4
        width: p.mode === "table" ? parent.width - 2 * theme.s5 : p.bodyW
        spacing: theme.s2

        SearchBar {
            id: bar
            theme: p.theme
            field: p.field
            width: parent.width
            onDown: p.focusContent()
            onSubmitted: if (p.looksLikeId) p.opened(p.query); else { debounce.stop(); p.load() }
            onTextChanged: debounce.restart()
        }
        Flow {   // scope, filters and Clear share one wrapping row: never a horizontal scroll
            width: parent.width
            spacing: theme.s2
            SegmentedScope {
                theme: p.theme
                current: p.field
                onPicked: function (v) { p.field = v; if (p.query !== "") p.load() }
            }
            FilterChip { theme: p.theme; text: "Deployer only"; on: p.deployerOnly; onToggled: p.deployerOnly = !p.deployerOnly }
            // Rows carry the IDL CID, not whether the file can be fetched: the chip says "With an interface", the plate says "IDL available".
            FilterChip { theme: p.theme; text: "With an interface"; on: p.idlOnly; onToggled: p.idlOnly = !p.idlOnly }
            FilterChip { visible: p.hasVerdict; theme: p.theme; text: p.fromCache ? "Matched on file" : "Verified here"; on: p.verifiedActive; onToggled: p.verifiedOnly = !p.verifiedOnly }
            Action { visible: p.query !== "" || p.filtered || p.chosen; theme: p.theme; text: "Clear"; link: true; bordered: false; flat: true; implicitHeight: 28; onTriggered: p.clearAll() }
        }
        Flow {   // count line, Refresh, then the Cards | Table choice
            width: parent.width
            spacing: theme.s3
            Text {
                visible: p.countText !== ""
                width: Math.min(implicitWidth, parent.width)
                topPadding: 6
                color: p.error !== "" || p.refreshError !== "" ? theme.info : theme.textMuted   // a failed read is "an attempt failed, nothing concluded": info, as in the error panel
                font.pixelSize: theme.sizeSmall
                wrapMode: Text.Wrap
                textFormat: Text.PlainText   // core errors carry remote text
                text: p.countText
            }
            Action {   // Refresh: the list is read again from the chain. Busy while it runs; the same row of Tab stops as Clear
                visible: !p.looksLikeId && !(p.error !== "" && p.entries.length === 0)
                opacity: p.loading ? 0.6 : 1   // busy: it stays focusable (a disabled item would drop the keyboard focus), a second press does nothing
                theme: p.theme
                text: p.refreshing ? "Refreshing" : "Refresh from the chain"
                Accessible.name: p.refreshing ? "Refreshing the list from the chain" : "Refresh the list from the chain"
                link: true; bordered: false; flat: true; implicitHeight: 28
                onTriggered: if (!p.loading) p.load(true)
            }
            SegmentedScope {   // Cards | Table: the same rows, grouped by program or one row for each entry
                visible: !p.looksLikeId
                theme: p.theme
                label: "Show as"
                values: ["cards", "table"]
                current: p.mode
                onPicked: function (v) { p.mode = v }
            }
            SegmentedScope {   // the order of the cards and the rows: a fact about each one, never a rank. Not on the home: each shelf prints its own rule
                visible: !p.looksLikeId && !p.browsing
                theme: p.theme
                label: "Sort by"
                values: ["newest", "name"]
                words: ({ newest: "Newest registered", name: "Name A to Z" })
                current: p.sort
                onPicked: function (v) { p.sort = v }
            }
        }
        Rectangle {   // a cache answer (ADR-28): said once, in words, above the cards or the rows. The cache is a record, not a read.
            visible: p.fromCache && !p.looksLikeId && p.entries.length > 0
            width: parent.width
            height: note.implicitHeight + 2 * theme.s2
            radius: theme.radius
            color: "transparent"
            border.width: theme.hairline
            border.color: theme.edgeStrong
            Accessible.role: Accessible.StaticText
            Accessible.name: "Not live. " + note.text
            Text {
                id: note
                x: theme.s3; y: theme.s2
                width: parent.width - 2 * theme.s3
                wrapMode: Text.Wrap
                color: theme.textMuted
                font.pixelSize: theme.sizeSmall
                textFormat: Text.PlainText
                text: p.fromCache ? "Not live: the programs and verdicts below are from the local index, " + theme.age(p.source.cache_age_secs) + " old. Refresh to read the chain." : ""
            }
        }
    }

    Rectangle { id: rule; anchors { left: parent.left; right: parent.right; top: top.bottom; topMargin: theme.s2 } height: 1; color: theme.edge }

    Action {
        visible: p.looksLikeId
        theme: p.theme
        anchors { left: parent.left; top: rule.bottom; margins: theme.s5 }
        text: "Look up program " + p.shortId(p.query)
        primary: true
        onTriggered: p.opened(p.query)
    }

    // Cards: the home, or the results as cards. Scrolls as one page; the shelves are not scrollers.
    Flickable {
        id: store
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        visible: p.mode === "cards" && !p.looksLikeId && p.error === "" && p.groups.length > 0
        clip: true
        contentWidth: width
        contentHeight: body.height + 2 * theme.s5
        boundsBehavior: Flickable.StopAtBounds
        Accessible.role: Accessible.Pane
        Accessible.name: p.browsing ? "Store home" : "Programs" + (p.fromCache ? ", from the local index, not live" : "")

        Column {
            id: body
            x: Math.round((store.width - width) / 2)
            y: theme.s5
            width: p.bodyW
            spacing: theme.s5

            StoreHome {
                visible: p.browsing
                theme: p.theme
                width: parent.width
                rows: p.shown
                groups: p.groups
                icons: p.icons
                fromCache: p.fromCache
                selectedProgram: p.selected
                onOpened: function (program) { p.opened(program) }
                onSeeAll: function (id) { p.showShelf(id) }
                onTagPicked: function (tag) { p.showTag(tag) }
            }
            Column {   // results
                visible: !p.browsing
                width: parent.width
                spacing: theme.s3
                Action {   // back to the home from a chosen shelf or tile
                    id: allShelves
                    visible: p.chosen
                    theme: p.theme
                    text: "All shelves"
                    link: true; flat: true; bordered: false; implicitHeight: 28
                    onTriggered: p.clearAll()
                }
                SectionTitle { visible: p.chosen && p.picked !== null; theme: p.theme; width: parent.width; text: p.picked ? p.picked.title : ""; count: p.picked ? String(p.picked.count) : ""; ground: p.theme.page }
                Text {
                    visible: p.chosen && p.picked !== null
                    width: parent.width
                    text: p.picked ? p.picked.rule : ""
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    color: theme.textMuted
                    font.pixelSize: theme.sizeSmall
                }
                CardGrid {
                    theme: p.theme
                    width: parent.width
                    groups: p.groups
                    icons: p.icons
                    fromCache: p.fromCache
                    selectedProgram: p.selected
                    onOpened: function (program) { p.opened(program) }
                }
            }
        }
        Rectangle {   // thin scroll indicator in the palette
            visible: store.visibleArea.heightRatio < 1
            x: store.width - 4; width: 3; radius: 1.5
            y: store.visibleArea.yPosition * store.height
            height: store.visibleArea.heightRatio * store.height
            color: theme.edgeStrong
        }
    }
    // Keyboard focus moving to a card or tile below the fold scrolls it into view.
    Connections {
        target: p.Window.window
        ignoreUnknownSignals: true
        function onActiveFocusItemChanged() {
            var it = p.Window.window ? p.Window.window.activeFocusItem : null
            if (!it || !store.visible) return
            for (var q = it; q; q = q.parent) {
                if (q !== store.contentItem) continue
                var y = it.mapToItem(store.contentItem, 0, 0).y
                if (y < store.contentY) store.contentY = Math.max(0, y - theme.s3)
                else if (y + it.height > store.contentY + store.height) store.contentY = Math.min(store.contentHeight - store.height, y + it.height - store.height + theme.s3)
                return
            }
        }
    }

    // Table: today's list, one row for each entry.
    ListView {
        id: list
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        visible: p.mode === "table" && !p.looksLikeId
        clip: true
        model: p.shown
        activeFocusOnTab: true
        keyNavigationEnabled: true
        currentIndex: 0
        boundsBehavior: Flickable.StopAtBounds
        Keys.onReturnPressed: if (currentItem) p.opened(p.shown[currentIndex].program)
        Accessible.role: Accessible.List
        Accessible.name: "Registry entries" + (p.fromCache ? ", from the local index, not live" : "")

        delegate: EntryRow {
            required property var modelData
            required property int index
            theme: p.theme
            row: modelData
            width: ListView.view.width
            selected: p.selectedRow === index
            focusRing: list.activeFocus && theme.keyNav && list.currentIndex === index
            trustColumn: p.hasVerdict
            fromCache: p.fromCache
            detailVerdict: p.detailVerdict
            idText: p.shortId(modelData.program)
            onActivated: { list.currentIndex = index; p.opened(modelData.program) }
        }

        Rectangle {   // thin scroll indicator in the palette
            visible: list.visibleArea.heightRatio < 1
            x: list.width - 4; width: 3; radius: 1.5
            y: list.visibleArea.yPosition * list.height
            height: list.visibleArea.heightRatio * list.height
            color: theme.edgeStrong
        }
    }

    PlaceholderRows {   // first load, or the retry after an error: rows or cards stand in, nothing blank
        visible: !p.looksLikeId && p.loading && p.entries.length === 0
        theme: p.theme
        kind: p.mode === "cards" ? "cards" : "rows"
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
    }

    ErrorPanel {
        visible: !p.looksLikeId && !p.loading && p.error !== ""
        theme: p.theme
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        raw: p.error
        onRetried: p.load()
        onOpenSettings: p.openSettings()
    }

    EmptyState {
        id: empty
        readonly property bool none: p.entries.length === 0 && p.query === ""   // a registry with nothing in it yet
        readonly property bool searchOnly: p.query !== "" && !p.filtered && !p.chosen
        visible: !p.looksLikeId && !p.loading && p.error === "" && p.shown.length === 0
        theme: p.theme
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        title: none ? (p.mode === "cards" ? "No programs registered yet" : "No entries yet")
            : p.entries.length > 0 || p.chosen ? (p.mode === "cards" ? "No program matches these filters" : "No entry matches these filters")
            : p.mode === "cards" ? "No program matches" : "No entry matches"
        command: none ? "lez-registry apply --author <your account> --dry-run" : ""   // the one way to fill an empty registry: a command to copy (writes go through the CLI, ADR-12)
        line: none ? "Registered programs appear here. Register one from the command line, then refresh."
            : p.entries.length > 0 ? "Clear the filters to see the other " + (p.mode === "cards" ? p.totalPrograms + (p.totalPrograms === 1 ? " program." : " programs.") : p.entries.length + (p.entries.length === 1 ? " entry." : " entries."))
            : "Try another " + p.field + ", or paste a program ID."
        actionText: none ? "Refresh from the chain" : searchOnly ? "Clear search" : "Clear filters"
        hint: none ? "This view only reads the registry. Writes go through the command line."
            : "A program appears here once its author registers it. Run lez-registry register, or lez-registry apply for a project file, in a terminal."
        onActed: if (none) p.load(true); else p.clearAll()
    }
}
