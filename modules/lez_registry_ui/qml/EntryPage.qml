// Entry detail: the trust plate first (verdict on this machine, kind, freshness, verify command), then the IDL,
// source and build fields, registration details and other descriptions. Reads through the funnel in Main.qml (`core`). Facts only: no score, no ranking.
import QtQuick
import "components"

Item {
    id: p
    required property Theme theme
    required property var core
    property string program: ""           // program ID to show; "" = nothing chosen
    property bool showBack: false         // narrow layout: the detail replaces the list
    signal back()
    signal opened(string program)
    signal openSettings()                 // the error panel's button: Main.qml switches to Settings

    property var resolved: null           // the resolveProgram reply
    property var thirdParty: []
    property bool loading: false
    property string error: ""
    property int seq: 0
    property var viewing: null            // a third-party entry opened from "Other descriptions", or null for the deployer's
    // The reply the plate and the IDL show. With a third-party entry open nothing of the deployer's reply is kept except the
    // fact that the program has a header: the verdict comes from `localMark` with the entry's author (ADR-26, key program:author,
    // read live), the IDL was not read (a third-party entry in `thirdPartyEntries` carries idl_cid and idl_sha256, never a status),
    // and freshness is only known from the verdict: `localMark` with `author` reads the loader header now, and a result counts only
    // while the header holds the entry's image ID (sdk Results::counted), so a result verdict means "current, read live", the
    // verdict `stale` means stale, and `unverified` says nothing (no entry, no header, or no result on file): "unchecked".
    property var tpMark: null             // localMark reply { mark, verdict, result } for the open third-party entry
    property bool tpFailed: false         // localMark could not answer (older core, or an error): nothing was checked
    property int tpSeq: 0
    function loadMark() {
        tpMark = null
        tpFailed = false
        if (!viewing) return
        var mine = ++tpSeq
        core("localMark", { program: viewing.program, author: viewing.author }, function (r) {
            if (mine !== tpSeq) return
            if (typeof r === "string" || !r || typeof r.verdict !== "string") tpFailed = true
            else tpMark = r
        })
    }
    onViewingChanged: { loadMark(); scroll.contentY = 0 }   // another entry opens at its top, not at the old scroll offset
    readonly property string tpFresh: tpMark === null ? "unchecked" : tpMark.verdict === "stale" ? "stale"
        : ["match", "mismatch", "build-failed", "source-unavailable"].indexOf(tpMark.verdict) >= 0 ? "fresh" : "unchecked"
    readonly property var shown: !resolved || !viewing ? resolved : {
        registered: resolved.registered, entry: viewing, kind: "third-party", source: "live", thirdPartyView: true,
        checked: tpMark !== null, pending: tpMark === null && !tpFailed,
        freshness: tpFresh,
        idl: { status: "not-checked" },
        label: tpMark !== null ? { text: "", kind: "third-party", freshness: tpFresh, verified: tpMark.verdict === "match", verdict: tpMark.verdict } : null,
        local_result: tpMark !== null ? tpMark.result : null }
    readonly property var entry: viewing ? viewing : resolved ? resolved.entry : null
    // The deployer's verdict for the list row of the open program ("" until read). A third-party entry has its own verdict on the
    // plate only: the row of the program keeps its own.
    readonly property string trust: entry && !loading && !viewing ? plate.verdict : ""

    function stamp(ms) { return ms ? new Date(ms).toISOString().slice(0, 16).replace("T", " ") + " UTC" : "" }
    function load() {
        resolved = null
        viewing = null
        thirdParty = []
        error = ""
        scroll.contentY = 0
        if (program === "") return
        var mine = ++seq
        loading = true
        core("resolveProgram", { program: program }, function (r) {
            if (mine !== seq) return
            loading = false
            if (typeof r === "string") { error = r; return }
            resolved = r
            // Only third-party entries describe this program (no deployer entry): the pane stays loading until they are read,
            // then opens the first, so the list row never leads to a dead end.
            var only = !r.entry && r.third_party_count > 0 && typeof r.unsupported_layout !== "number"
            if (only) loading = true
            if (r.third_party_count > 0)
                core("thirdPartyEntries", { program: program }, function (t) {
                    if (mine !== seq) return
                    if (typeof t !== "string") thirdParty = t.entries || []
                    if (only) { loading = false; if (thirdParty.length > 0) viewing = thirdParty[0] }
                })
        })
    }
    onProgramChanged: load()
    Keys.onEscapePressed: if (viewing && resolved && resolved.entry) viewing = null; else if (showBack) back()

    // A focused control below the fold scrolls into view (a Flickable does not do this by itself).
    function reveal(item) {
        for (var a = item; a; a = a.parent) if (a === body) {
            var y = item.mapToItem(scroll.contentItem, 0, 0).y
            if (y < scroll.contentY + theme.s4) scroll.contentY = Math.max(0, y - theme.s4)
            else if (y + item.height > scroll.contentY + scroll.height - theme.s4) scroll.contentY = y + item.height - scroll.height + theme.s4
            return
        }
    }
    Connections {
        target: p.Window.window
        function onActiveFocusItemChanged() { if (p.Window.window.activeFocusItem) p.reveal(p.Window.window.activeFocusItem) }
    }
    Component.onCompleted: load()

    Rectangle { anchors.fill: parent; color: theme.panel }

    Action {
        id: backBtn
        visible: p.showBack
        theme: p.theme
        anchors { left: parent.left; top: parent.top; leftMargin: theme.s5 - theme.s4; topMargin: theme.s2 }
        text: "Back to list"
        bordered: false
        link: true
        onTriggered: p.back()
    }

    // A registry that uses a record layout newer than this module reads: no entry, and the way out is an update, not a retry.
    readonly property bool layoutBad: !loading && resolved !== null && entry === null && typeof resolved.unsupported_layout === "number"
    EmptyState {
        visible: p.program === "" || (!p.loading && p.error === "" && p.resolved !== null && p.entry === null && !p.layoutBad)
        theme: p.theme
        anchors.fill: parent
        readonly property int others: p.resolved ? p.resolved.third_party_count : 0   // > 0 here only when they could not be read
        title: p.program === "" ? "Choose a program" : others > 0 ? "No deployer entry" : "No registry entry"
        line: p.program === "" ? "Its entry, source and build details appear here."
            : others > 0 ? "No deployer entry exists for this program ID. " + others + " third-party " + (others === 1 ? "entry describes" : "entries describe") + " it, but they could not be read."
            : "Nothing is registered for this program ID. Anyone may add a third-party entry."
    }

    PlaceholderRows {   // never a blank pane while the chain is read
        visible: p.loading
        kind: "detail"
        theme: p.theme
        anchors { fill: parent; topMargin: p.showBack ? backBtn.height + theme.s2 : 0 }
    }

    ErrorPanel {
        visible: p.error !== "" || p.layoutBad
        theme: p.theme
        anchors { fill: parent; topMargin: p.showBack ? backBtn.height + theme.s2 : 0 }
        raw: p.error
        layout: p.layoutBad ? p.resolved.unsupported_layout : -1
        what: "entry"
        onRetried: p.load()
        onOpenSettings: p.openSettings()
    }

    Flickable {
        id: scroll
        visible: p.entry !== null
        anchors { fill: parent; topMargin: p.showBack ? backBtn.height + theme.s2 : 0 }
        contentWidth: width
        contentHeight: body.height + 2 * theme.s6
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: body
            x: Math.max(theme.s5, (scroll.width - width) / 2)
            y: theme.s6
            width: Math.min(theme.contentMax, scroll.width - 2 * theme.s5)
            spacing: theme.s4

            Rectangle {   // a third-party entry is open: whose claim it is, and the way back
                id: banner
                objectName: "thirdPartyBanner"
                visible: p.viewing !== null
                width: parent.width
                height: visible ? bannerCol.height + 2 * theme.s3 : 0
                radius: theme.radius
                color: theme.raised
                border.width: theme.hairline
                border.color: theme.edgeStrong
                readonly property string said: p.viewing ? "by " + p.viewing.author_label + ", who did not deploy this program" : ""
                Column {
                    id: bannerCol
                    x: theme.s4; y: theme.s3
                    width: parent.width - 2 * theme.s4
                    spacing: theme.s1
                    Row {
                        spacing: theme.s2
                        Mark { theme: p.theme; size: 12; variant: "open"; tone: theme.textMuted; y: 3 }
                        Text {
                            width: bannerCol.width - 12 - theme.s2
                            text: "This entry is " + banner.said + "."
                            textFormat: Text.PlainText   // the author label comes from the chain
                            wrapMode: Text.Wrap
                            color: theme.text; font.pixelSize: theme.sizeBody
                        }
                    }
                    Text {   // no deployer entry: say so, and why this entry is the one open
                        visible: p.resolved !== null && p.resolved.entry === null
                        width: bannerCol.width
                        text: p.resolved && p.resolved.entry === null ? "No deployer entry exists for this program ID. " + p.resolved.third_party_count + " third-party "
                            + (p.resolved.third_party_count === 1 ? "entry describes" : "entries describe") + " it. This is the first; the others are under Other descriptions." : ""
                        wrapMode: Text.Wrap
                        color: theme.textMuted; font.pixelSize: theme.sizeBody
                    }
                    Action {
                        visible: p.resolved !== null && p.resolved.entry !== null
                        theme: p.theme
                        text: "Show the deployer's entry"
                        bordered: false; link: true; flat: true
                        onTriggered: p.viewing = null
                    }
                }
            }

            Row {
                spacing: theme.s3
                Text {
                    id: nm
                    text: p.entry ? p.entry.name : ""
                    textFormat: Text.PlainText   // names come from the chain: never rich text
                    width: Math.min(implicitWidth, body.width - ver.implicitWidth - theme.s3)
                    elide: Text.ElideRight
                    color: theme.text
                    font.family: theme.display
                    font.pixelSize: theme.sizeH1
                    font.weight: Font.DemiBold
                    font.features: ["lnum"]   // lining figures, as in EntryRow
                }
                Text {
                    id: ver
                    y: nm.baselineOffset - baselineOffset
                    text: p.entry ? p.entry.version : ""
                    textFormat: Text.PlainText
                    color: theme.textMuted
                    font.family: theme.mono
                    font.pixelSize: theme.sizeData
                }
            }

            Text {
                width: Math.min(parent.width, 640)
                text: p.entry ? p.entry.description : ""
                color: theme.text
                font.pixelSize: theme.sizeBody
                lineHeight: 1.35
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
            }
            Text {
                visible: p.entry && p.entry.tags.length > 0
                width: parent.width
                text: p.entry ? "Tags: " + p.entry.tags.join(", ") : ""
                textFormat: Text.PlainText
                color: theme.textMuted
                font.pixelSize: theme.sizeSmall
                wrapMode: Text.Wrap
            }

            TrustPlate { id: plate; objectName: "trustPlate"; theme: p.theme; width: parent.width; resolved: p.shown; program: p.program }

            SectionTitle { theme: p.theme; width: parent.width; text: "Interface (IDL)" }
            IdlPanel { theme: p.theme; width: parent.width; idl: p.shown ? p.shown.idl : null }

            SectionTitle { theme: p.theme; width: parent.width; text: "Source and build" }
            Column {
                width: parent.width
                Field { theme: p.theme; label: "Repository"; copyable: true; value: p.entry ? p.entry.source_url : ""; mono: true }
                Field { theme: p.theme; label: "Commit"; copyable: true; value: p.entry ? p.entry.source_commit : ""; mono: true }
                Field { theme: p.theme; label: "Source archive"; copyable: true; value: p.entry && p.entry.source_cid ? p.entry.source_cid : ""; mono: true }
                Field { theme: p.theme; label: "Archive SHA-256"; copyable: true; value: p.entry && p.entry.source_sha256 ? p.entry.source_sha256 : ""; mono: true }
                Field { theme: p.theme; label: "Builder"; value: p.entry ? p.entry.build.builder : ""; mono: true }
                Field { theme: p.theme; label: "Manifest path"; value: p.entry ? p.entry.build.manifest_path : ""; mono: true }
                Field { theme: p.theme; label: "Binary"; value: p.entry ? p.entry.build.bin : ""; mono: true }
                Field { theme: p.theme; label: "Features"; value: p.entry ? p.entry.build.features : ""; mono: true }
                Field { theme: p.theme; label: "Locked build"; value: p.entry ? (p.entry.build.locked ? "yes" : "no") : "" }
                Field { theme: p.theme; label: "IDL CID"; copyable: true; value: p.entry ? p.entry.idl_cid : ""; mono: true }
                Field { theme: p.theme; label: "IDL SHA-256"; copyable: true; value: p.entry ? p.entry.idl_sha256 : ""; mono: true }
            }

            SectionTitle { theme: p.theme; width: parent.width; text: "Registration details" }
            Column {
                width: parent.width
                Field { theme: p.theme; label: "Author account"; copyable: true; value: p.entry ? p.entry.author : ""; mono: true }
                Field { theme: p.theme; label: "Program ID"; copyable: true; value: p.entry ? p.entry.program : ""; mono: true }
                Field { theme: p.theme; label: "Image ID"; copyable: true; value: p.entry ? p.entry.image_id : ""; mono: true }
                Field { theme: p.theme; label: "Loader header"; value: p.resolved && p.resolved.header_immutable === true ? "immutable" : "" }
                Field { theme: p.theme; label: "Registered"; value: p.entry ? p.stamp(p.entry.registered_at_ms) : ""; mono: true }
                Field { theme: p.theme; label: "Updated"; value: p.entry ? p.stamp(p.entry.updated_at_ms) + "  (revision\u00a0" + p.entry.revision + ")" : ""; mono: true }
            }

            SectionTitle { theme: p.theme; width: parent.width; text: "Other descriptions"; count: p.resolved ? "(" + p.resolved.third_party_count + ")" : "" }
            Text {
                visible: p.resolved && p.resolved.third_party_count === 0
                text: "No one else has described this program."
                color: theme.textMuted
                font.pixelSize: theme.sizeBody
            }
            Column {
                width: parent.width
                Repeater {
                    model: p.thirdParty
                    delegate: Item {
                        id: tp
                        required property var modelData
                        objectName: "thirdPartyRow"
                        readonly property bool open: p.viewing !== null && p.viewing.author === modelData.author   // by author: a model object is not identical to the one in `viewing`
                        width: body.width
                        height: theme.rowHeight
                        activeFocusOnTab: true
                        Accessible.role: Accessible.Button
                        Accessible.name: "Open " + modelData.name + " " + modelData.version + " by " + modelData.author_label + ", third-party entry"
                        Accessible.onPressAction: tp.openIt()
                        Keys.onReturnPressed: tp.openIt()
                        Keys.onSpacePressed: tp.openIt()
                        function openIt() { p.viewing = modelData; scroll.contentY = 0 }
                        Rectangle { anchors.fill: parent; color: tp.open ? theme.rowSelected : "transparent" }   // the one fill: hover draws an outline lozenge only
                        Rectangle {   // lozenge in the page margin: gold when this entry is open, an outline in textMuted on hover
                            visible: tp.open || rowHover.hovered
                            x: -theme.s3; width: 8; height: 8; anchors.verticalCenter: parent.verticalCenter; rotation: 45
                            color: tp.open ? theme.gold : "transparent"
                            border.width: tp.open ? 0 : theme.hairline; border.color: theme.textMuted
                        }
                        HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: { tp.forceActiveFocus(); tp.openIt() } }
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
                        Text {
                            id: tpn
                            x: 0; y: 6
                            width: Math.min(implicitWidth, parent.width - kb.width - tpv.implicitWidth - 2 * theme.s3)
                            elide: Text.ElideRight
                            textFormat: Text.PlainText
                            text: tp.modelData.name
                            color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold
                            font.features: ["lnum"]
                        }
                        Text {
                            id: tpv
                            x: tpn.width + theme.s2; y: tpn.y + tpn.baselineOffset - baselineOffset
                            textFormat: Text.PlainText
                            text: tp.modelData.version
                            color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeSmall
                        }
                        Text {
                            x: 0; anchors.bottom: parent.bottom; anchors.bottomMargin: 7
                            width: parent.width - kb.width - theme.s3
                            elide: Text.ElideRight
                            textFormat: Text.PlainText
                            text: tp.modelData.author_label + "   " + p.stamp(tp.modelData.updated_at_ms)
                            color: theme.textMuted; font.pixelSize: theme.sizeSmall
                        }
                        KindBadge { id: kb; theme: p.theme; kind: tp.modelData.kind; anchors { right: parent.right; verticalCenter: parent.verticalCenter } }
                        Rectangle {   // keyboard focus ring, inset
                            visible: tp.activeFocus
                            anchors.fill: parent; anchors.margins: 2
                            color: "transparent"; border.width: 2; border.color: theme.goldBright; radius: theme.radius
                        }
                    }
                }
            }
        }

        Rectangle {
            visible: scroll.visibleArea.heightRatio < 1
            x: scroll.width - 4; width: 3; radius: 1.5
            y: scroll.visibleArea.yPosition * scroll.height
            height: scroll.visibleArea.heightRatio * scroll.height
            color: theme.edgeStrong
        }
    }
}
