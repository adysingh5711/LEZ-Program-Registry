// Search and list. Calls listEntries / searchEntries through the funnel in Main.qml (`core`). No ranking, no score.
import QtQuick
import "components"

Item {
    id: p
    required property Theme theme
    required property var core            // Main.qml's call(method, args, done)
    property string selected: ""          // program ID shown in the detail pane
    signal opened(string program)

    property string field: "name"         // which entry field the query matches
    property var entries: []
    property var source: "live"
    property bool loading: false
    property string error: ""
    readonly property string query: input.text.trim()
    readonly property bool looksLikeId: /^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(query)
    property int seq: 0                   // drops replies from an older request

    function load() {
        var mine = ++seq
        loading = true
        error = ""
        var args = {}
        if (query !== "") args[field] = query
        core(query === "" ? "listEntries" : "searchEntries", args, function (r) {
            if (mine !== seq) return
            loading = false
            if (typeof r === "string") { error = r; entries = []; return }
            // The core already puts deployer entries first; a stable sort keeps that true for any reply.
            var es = (r.entries || []).slice()
            es.sort(function (a, b) { return (a.kind === "deployer" ? 0 : 1) - (b.kind === "deployer" ? 0 : 1) })
            entries = es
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
                KeyNavigation.tab: nameTab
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
        Row {
            x: -theme.s4   // the tab labels line up with the field above; the hit areas reach past it
            spacing: theme.s1
            Action { id: nameTab; theme: p.theme; text: "Name"; bordered: false; active: p.field === "name"; onTriggered: { p.field = "name"; p.load() }
                KeyNavigation.tab: authorTab }
            Action { id: authorTab; theme: p.theme; text: "Author"; bordered: false; active: p.field === "author"; onTriggered: { p.field = "author"; p.load() }
                KeyNavigation.tab: tagTab }
            Action { id: tagTab; theme: p.theme; text: "Tag"; bordered: false; active: p.field === "tag"; onTriggered: { p.field = "tag"; p.load() }
                KeyNavigation.tab: list }
        }
        Text {
            width: parent.width
            color: p.error !== "" ? theme.danger : theme.textMuted   // a cache age is a known fact, not "could not conclude"
            font.pixelSize: theme.sizeSmall
            wrapMode: Text.Wrap
            textFormat: Text.PlainText   // core errors carry remote text
            text: p.loading ? "Reading the chain"
                : p.error !== "" ? p.error
                : p.entries.length + (p.entries.length === 1 ? " entry" : " entries")
                  + (typeof p.source === "object" ? ", from the local index (" + p.source.cache_age_secs + " s old)" : "")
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
        model: p.entries
        activeFocusOnTab: true
        keyNavigationEnabled: true
        currentIndex: 0
        boundsBehavior: Flickable.StopAtBounds
        Keys.onReturnPressed: if (currentItem) p.opened(p.entries[currentIndex].program)
        Accessible.role: Accessible.List
        Accessible.name: "Registry entries"

        delegate: Rectangle {
            id: row
            required property var modelData
            required property int index
            width: ListView.view.width
            height: theme.rowHeight
            color: p.selected === modelData.program || hover.hovered ? theme.raised : "transparent"
            Accessible.role: Accessible.ListItem
            Accessible.name: modelData.name + " " + modelData.version + " by " + modelData.author_label
            Rectangle { visible: p.selected === row.modelData.program; width: 2; height: parent.height; color: theme.gold }
            Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: theme.s5 } height: 1; color: theme.edge }
            Rectangle {   // keyboard focus ring, inset so it stays inside the row
                visible: list.activeFocus && list.currentIndex === row.index
                anchors.fill: parent; anchors.margins: 2
                color: "transparent"; border.width: 2; border.color: theme.goldBright; radius: theme.radius
            }

            Item {
                anchors { left: parent.left; leftMargin: theme.s5; top: parent.top; topMargin: 6; right: kind.left; rightMargin: theme.s3 }
                height: nm.height
                Text {
                    id: nm
                    text: row.modelData.name
                    width: Math.min(implicitWidth, parent.width - ver.implicitWidth - theme.s2)
                    elide: Text.ElideRight
                    textFormat: Text.PlainText   // names come from the chain: never rich text
                    color: theme.text
                    font.family: theme.display
                    font.pixelSize: theme.sizeH2
                    font.weight: Font.DemiBold
                }
                Text {
                    id: ver
                    x: nm.width + theme.s2
                    y: nm.baselineOffset - baselineOffset
                    text: row.modelData.version
                    textFormat: Text.PlainText
                    color: theme.textMuted
                    font.family: theme.mono
                    font.pixelSize: theme.sizeSmall
                }
            }
            Row {
                anchors { left: parent.left; leftMargin: theme.s5; bottom: parent.bottom; bottomMargin: 7; right: kind.left; rightMargin: theme.s3 }
                spacing: theme.s3
                Text { text: row.modelData.author_label; textFormat: Text.PlainText; color: theme.textMuted; font.pixelSize: theme.sizeSmall; elide: Text.ElideRight; width: Math.min(implicitWidth, 140) }
                Text { text: p.shortId(row.modelData.program); color: theme.textFaint; font.family: theme.mono; font.pixelSize: theme.sizeSmall }
                Text { visible: row.modelData.no_program === true; text: "no program on chain"; color: theme.info; font.pixelSize: theme.sizeSmall }
            }
            KindBadge { id: kind; theme: p.theme; kind: row.modelData.kind; anchors { right: parent.right; rightMargin: theme.s5; verticalCenter: parent.verticalCenter } }

            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: { list.currentIndex = row.index; p.opened(row.modelData.program) } }
        }

        Rectangle {   // thin scroll indicator in the palette
            visible: list.visibleArea.heightRatio < 1
            x: list.width - 4; width: 3; radius: 1.5
            y: list.visibleArea.yPosition * list.height
            height: list.visibleArea.heightRatio * list.height
            color: theme.edgeStrong
        }
    }

    EmptyState {
        visible: !p.looksLikeId && !p.loading && p.entries.length === 0
        theme: p.theme
        anchors { left: parent.left; right: parent.right; top: rule.bottom; bottom: parent.bottom }
        title: p.error !== "" ? "The registry could not be read" : p.query === "" ? "No entries yet" : "No entry matches"
        line: p.error !== "" ? "Check the sequencer URL in settings, then retry." : p.query === "" ? "Registered programs appear here." : "Try another " + p.field + ", or paste a program ID."
        lineColor: p.error !== "" ? theme.danger : theme.textMuted
        Action {
            visible: p.error !== ""
            theme: p.theme
            anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: 72 }
            text: "Retry"
            primary: true
            onTriggered: p.load()
        }
    }
}
