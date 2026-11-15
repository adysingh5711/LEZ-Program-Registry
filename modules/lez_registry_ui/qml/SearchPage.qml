// Search and list. Calls listEntries / searchEntries through the funnel in Main.qml (`core`). No ranking, no score.
import QtQuick
import "components"

Item {
    id: p
    required property Theme theme
    required property var core            // Main.qml's call(method, args, done)
    property string selected: ""          // program ID shown in the detail pane
    property string detailVerdict: ""     // the open entry's verdict from the detail pane: it wins for the selected row
    signal opened(string program)
    signal openSettings()

    property string field: "name"         // which entry field the query matches
    property var entries: []
    property var source: "live"
    property bool loading: false
    property string error: ""
    property string refreshError: ""      // a Refresh that failed while rows were already listed: they stay, the count line says so
    property bool refreshing: false       // the running load is a Refresh (full: true)
    readonly property string query: input.text.trim()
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
    readonly property bool filtered: deployerOnly || idlOnly || verifiedActive
    readonly property var shown: entries.filter(function (e) {
        return (!deployerOnly || e.kind === "deployer") && (!idlOnly || !!e.idl_cid) && (!verifiedActive || e.verdict === "match")
    })
    function clearAll() { input.text = ""; deployerOnly = false; idlOnly = false; verifiedOnly = false }
    // "/" jumps to the search field from anywhere in this page; Esc clears the query, then the filters.
    Keys.onPressed: function (ev) {
        if (ev.key === Qt.Key_Slash && !ev.modifiers) { input.forceActiveFocus(); ev.accepted = true }
        else if (ev.key === Qt.Key_Escape && (query !== "" || filtered)) { if (query !== "") input.text = ""; else { deployerOnly = false; idlOnly = false; verifiedOnly = false } ev.accepted = true }
    }

    // load(true) is Refresh: `full: true` reads every row from the chain (rows with no local record keep the name and version of
    // the first read otherwise, docs/integrate.md "List rows", ADR-28). A failed Refresh keeps the rows that are already listed.
    function load(full) {
        var mine = ++seq
        var keep = full === true && entries.length > 0
        loading = true
        refreshing = full === true
        error = ""
        refreshError = ""
        var args = {}
        if (query !== "") args[field] = query
        if (full === true) args.full = true
        core(query === "" ? "listEntries" : "searchEntries", args, function (r) {
            if (mine !== seq) return
            loading = false
            refreshing = false
            if (typeof r === "string") { if (keep) refreshError = r.replace(/^error:\s*/, ""); else { error = r; entries = [] } return }
            // The core already puts deployer entries first; a stable sort keeps that true for any reply.
            var es = (r.entries || []).map(function (e, i) { return [e, i] })
            es.sort(function (a, b) { return ((a[0].kind === "deployer" ? 0 : 1) - (b[0].kind === "deployer" ? 0 : 1)) || a[1] - b[1] })
            entries = es.map(function (x) { return x[0] })
            source = r.source
        })
    }
    function shortId(id) { return id.length > 14 ? id.slice(0, 6) + "…" + id.slice(-5) : id }
    Component.onCompleted: load()
    Timer { id: debounce; interval: 250; onTriggered: p.load() }

    Column {
        id: top
        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: theme.s5; rightMargin: theme.s5; topMargin: theme.s4 }
        spacing: theme.s2

        Rectangle {
            id: box
            width: parent.width
            height: theme.controlHeight
            radius: theme.radius
            color: theme.raised
            border.width: input.activeFocus ? 2 : 1
            border.color: input.activeFocus ? theme.goldBright : theme.edgeStrong
            TextInput {
                id: input
                anchors { fill: parent; leftMargin: theme.s3; rightMargin: theme.s3 }
                verticalAlignment: TextInput.AlignVCenter
                color: theme.text
                font.pixelSize: theme.sizeBody
                clip: true
                selectByMouse: true
                selectionColor: theme.gold
                selectedTextColor: theme.goldInk
                activeFocusOnTab: true
                Keys.onDownPressed: list.forceActiveFocus()
                Keys.onReturnPressed: if (p.looksLikeId) p.opened(p.query); else { debounce.stop(); p.load() }
                onTextChanged: debounce.restart()
                Accessible.name: "Search programs"
            }
            Text {
                anchors { fill: parent; leftMargin: theme.s3 }
                verticalAlignment: Text.AlignVCenter
                visible: input.text === ""
                text: "Search by " + p.field + ", or paste a program ID"
                color: theme.textFaint
                font.pixelSize: theme.sizeBody
            }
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
            // Rows carry the IDL CID, not whether the file can be fetched: the chip says "Has IDL", the plate says "IDL available".
            FilterChip { theme: p.theme; text: "Has IDL"; on: p.idlOnly; onToggled: p.idlOnly = !p.idlOnly }
            FilterChip { visible: p.hasVerdict; theme: p.theme; text: "Verified here"; on: p.verifiedActive; onToggled: p.verifiedOnly = !p.verifiedOnly }
            Action { visible: p.query !== "" || p.filtered; theme: p.theme; text: "Clear"; link: true; bordered: false; flat: true; implicitHeight: 28; onTriggered: p.clearAll() }
        }
        Flow {   // count line, then Refresh
            width: parent.width
            spacing: theme.s2
            Text {
                width: Math.min(implicitWidth, parent.width)
                topPadding: 6
                color: p.error !== "" || p.refreshError !== "" ? theme.info : theme.textMuted   // a failed read is "an attempt failed, nothing concluded": info, as in the error panel
                font.pixelSize: theme.sizeSmall
                wrapMode: Text.Wrap
                textFormat: Text.PlainText   // core errors carry remote text
                text: p.loading ? (p.refreshing ? "Refreshing from the chain" : "Reading the chain")
                    : p.error !== "" ? "The registry could not be read"
                    : p.refreshError !== "" ? "Refresh failed, the earlier list is shown. " + p.refreshError.slice(0, 120) + (p.refreshError.length > 120 ? "…" : "")
                    : (p.filtered ? p.shown.length + " of " + p.entries.length + (p.entries.length === 1 ? " entry" : " entries") : p.entries.length + (p.entries.length === 1 ? " entry" : " entries"))
                      + (typeof p.source === "object" ? ". Not live: entries and verdicts are from the local index, " + theme.age(p.source.cache_age_secs) + " old." : "")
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

    ListView {
        id: list
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        visible: !p.looksLikeId
        clip: true
        model: p.shown
        activeFocusOnTab: true
        keyNavigationEnabled: true
        currentIndex: 0
        boundsBehavior: Flickable.StopAtBounds
        Keys.onReturnPressed: if (currentItem) p.opened(p.shown[currentIndex].program)
        Accessible.role: Accessible.List
        Accessible.name: "Registry entries" + (typeof p.source === "object" ? ", from the local index, not live" : "")

        delegate: EntryRow {
            required property var modelData
            required property int index
            theme: p.theme
            row: modelData
            width: ListView.view.width
            selected: p.selectedRow === index
            focusRing: list.activeFocus && list.currentIndex === index
            trustColumn: p.hasVerdict
            fromCache: typeof p.source === "object"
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

    PlaceholderRows {   // first load, or the retry after an error: rows stand in, nothing blank
        visible: !p.looksLikeId && p.loading && p.entries.length === 0
        theme: p.theme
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
        visible: !p.looksLikeId && !p.loading && p.error === "" && p.shown.length === 0
        theme: p.theme
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        title: p.entries.length > 0 ? "No entry matches these filters" : p.query === "" ? "No entries yet" : "No entry matches"
        line: p.entries.length > 0 ? "Clear the filters to see the other " + p.entries.length + (p.entries.length === 1 ? " entry." : " entries.") : p.query === "" ? "Registered programs appear here." : "Try another " + p.field + ", or paste a program ID."
        Action {
            visible: p.entries.length > 0
            theme: p.theme
            anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: 104 }
            text: "Clear filters"
            primary: true
            onTriggered: p.clearAll()
        }
    }
}
