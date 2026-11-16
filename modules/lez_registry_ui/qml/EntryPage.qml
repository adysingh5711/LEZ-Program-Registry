// Entry detail, as a store detail page: the identity block (icon, name, version, kind and author, short ID), the trust plate (verdict on
// this machine, kind, freshness, verify command), the actions (Copy program ID, Verify here), then the tabs Overview, Interface, Source and
// build, Versions and Registrations. From a pane width of 880 px (theme.factsWidth) the identifiers sit in a facts column beside them; under 560 px the tabs are collapsible
// sections. Reads through the funnel in Main.qml (`core`). Facts only: no score, no ranking.
// The listing (icon, text, links) is read once for the open entry through the app's IconLoader (`icons`, size 128). It never blocks the page:
// a failed listing or icon is one fixed sentence in the Overview, and the trust plate does not look at it. An author icon is drawn only with
// the author label and the kind word beside it, and never changes a trust state.
// Opening an external link is not done: the host sandbox gives no safe way to open a URL, so a link is shown as text and host, and copied.
import QtQuick
import "components"
import "Icons.js" as Icons
import "Store.js" as Store

Item {
    id: p
    required property Theme theme
    required property var core
    property string program: ""           // program ID to show; "" = nothing chosen
    property bool showBack: false         // narrow layout: the detail replaces the list
    signal back()
    signal opened(string program)
    signal openSettings()                 // the error panel's button: Main.qml switches to Settings
    property var icons: null              // the app's IconLoader (Main.qml), or null: no listing is read and the program mark is drawn

    // Tabs (from theme.compactWidth) or collapsible sections (under it). `tab` is the open tab; `openSections` the expanded sections.
    property string tab: "overview"
    onTabChanged: scroll.floor = scroll.contentY + scroll.height
    property var openSections: ({ overview: true })
    readonly property bool stacked: width < theme.compactWidth
    readonly property bool wide: width >= theme.factsWidth
    function showTab(id) {
        tab = id
        var o = {}
        for (var k in openSections) o[k] = openSections[k]
        o[id] = true
        openSections = o
    }
    function toggleSection(id) {
        var o = {}
        for (var k in openSections) o[k] = openSections[k]
        o[id] = !o[id]
        openSections = o
    }
    // "Verify here": the command is on the Source and build tab. Nothing is run: the CLI does the rebuild (ADR-12).
    function showVerify() {
        showTab("source")
        Qt.callLater(function () { var y = verifyBlock.mapToItem(scroll.contentItem, 0, 0).y; scroll.contentY = Math.max(0, Math.min(y - theme.s4, scroll.contentHeight - scroll.height)) })
    }
    readonly property var tabModel: [
        { id: "overview", title: "Overview", count: "" },
        { id: "interface", title: "Interface", count: "" },
        { id: "source", title: "Source and build", count: "" },
        { id: "versions", title: "Versions", count: "" },
        { id: "registrations", title: "Registrations", count: String(regTotal) } ]
    readonly property int regTotal: resolved ? (resolved.entry ? 1 : 0) + Math.max(resolved.third_party_count, thirdParty.length) : 0

    // The listing of the open entry (the deployer's, or the third-party entry that is open). null until read, or when it names none.
    readonly property string listingCid: entry && entry.listing_cid ? entry.listing_cid : ""
    readonly property var listing: { if (!icons || icons.unsupported || listingCid === "") return null; icons.version; return icons.peek(listingCid) }   // an older core (no getListing): nothing is known, and no failure is claimed
    readonly property var listingIcon: listing ? listing.icon : null
    // (reads the entry, not `listingCid`: this runs from onEntryChanged, before the bindings that depend on it have updated)
    function askListing() { if (icons && entry && entry.listing_cid && entry.listing_sha256) icons.request(entry, icons.detailSize) }
    onEntryChanged: askListing()
    onIconsChanged: askListing()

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

    // The verdict of each other description, read one at a time when the Registrations tab is shown: author -> verdict name, or "failed".
    // Entries past the 20th are not read here: they say so, and opening one reads it.
    property var rowMarks: ({})
    property bool rmBusy: false
    readonly property bool regActive: entry !== null && (stacked ? openSections.registrations === true : tab === "registrations")
    onRegActiveChanged: readRowMarks()
    onThirdPartyChanged: { rowMarks = {}; readRowMarks() }
    function readRowMarks() {
        if (!regActive || rmBusy) return
        var next = null
        for (var i = 0; i < thirdParty.length && !next; i++) {
            var a = thirdParty[i].author
            if (rowMarks[a] !== undefined) continue
            if (i >= 20) { putMark(a, "skipped"); continue }
            next = thirdParty[i]
        }
        if (!next) return
        rmBusy = true
        var mine = seq
        core("localMark", { program: next.program, author: next.author }, function (r) {
            rmBusy = false
            if (mine !== seq) return
            putMark(next.author, typeof r === "string" || !r || typeof r.verdict !== "string" ? "failed" : r.verdict)
            readRowMarks()
        })
    }
    function putMark(author, v) {
        var m = {}
        for (var k in rowMarks) m[k] = rowMarks[k]
        m[author] = v
        rowMarks = m
    }
    property bool tpListFailed: false
    function load() {
        resolved = null
        viewing = null
        thirdParty = []
        tpListFailed = false
        tab = "overview"
        openSections = { overview: true }
        error = ""
        scroll.floor = 0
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
                    else tpListFailed = true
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
        // A short tab picked below the fold clamped the page back to the top (seen in Basecamp): a tab change keeps the page at least as
        // long as what was in view, until the next scroll.
        property real floor: 0
        contentHeight: Math.max(body.height + 2 * theme.s6, floor)
        onMovementStarted: floor = 0
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: body
            readonly property int factsW: 264
            readonly property int gap: theme.s6
            x: Math.max(theme.s5, (scroll.width - width) / 2)
            y: theme.s6
            width: Math.min(p.wide ? 1180 : theme.contentMax, scroll.width - 2 * theme.s5)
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
                            + (p.resolved.third_party_count === 1 ? "entry describes" : "entries describe") + " it. This is the first; the others are under Registrations." : ""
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

            Item {   // the main column, and from 880 px the facts column beside it
                id: cols
                width: parent.width
                height: Math.max(main.height, side.height)

                Column {
                    id: main
                    width: p.wide ? cols.width - body.factsW - body.gap : cols.width
                    spacing: theme.s4

                    // Identity block. The icon is the author's (deployer entry) or the program mark; the author label and the kind word are always beside it.
                    // A third-party entry never lends its icon to the program: the big tile stays the mark, and that entry's own icon is drawn at 40 px beside "Claim by ...".
                    Item {
                        id: ident
                        objectName: "identity"
                        width: parent.width
                        height: Math.max(bigIcon.height, info.height)
                        readonly property bool authorIcon: p.listingIcon !== null && p.listingIcon !== undefined
                        ProgramIcon {
                            id: bigIcon
                            theme: p.theme
                            program: p.program
                            size: 72
                            icon: p.viewing ? null : p.listingIcon
                            decorative: true
                        }
                        Column {
                            id: info
                            x: bigIcon.width + theme.s4
                            width: parent.width - x
                            spacing: theme.s2
                            Row {
                                spacing: theme.s3
                                Text {
                                    id: nm
                                    text: p.entry ? p.entry.name : ""
                                    textFormat: Text.PlainText   // names come from the chain: never rich text
                                    width: Math.min(implicitWidth, info.width - ver.implicitWidth - theme.s3)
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
                            Row {   // kind word and author label (a claim says "Claim by"); its own icon at 40 px only for an open third-party entry
                                spacing: theme.s2
                                width: parent.width
                                ProgramIcon {
                                    visible: p.viewing !== null && ident.authorIcon
                                    theme: p.theme; program: p.program; icon: p.listingIcon; size: 40; decorative: true
                                }
                                Flow {   // wraps under the badge when the 40 px icon leaves little room
                                    spacing: theme.s2
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: parent.width - (p.viewing !== null && ident.authorIcon ? 40 + theme.s2 : 0)
                                    KindBadge { id: idKind; theme: p.theme; kind: p.entry ? p.entry.kind : "deployer" }
                                    Text {
                                        width: Math.min(implicitWidth, parent.width)
                                        elide: Text.ElideRight
                                        textFormat: Text.PlainText   // chain text
                                        text: p.entry ? (p.viewing ? "Claim by " : "by ") + p.entry.author_label : ""
                                        color: theme.text; font.pixelSize: theme.sizeBody
                                    }
                                }
                            }
                            Row {   // short ID with its copy button; with an author icon on the page, the 20 px program mark beside it (the mark cannot be chosen)
                                spacing: theme.s2
                                ProgramMark { visible: ident.authorIcon; theme: p.theme; program: p.program; size: 20; decorative: true; anchors.verticalCenter: parent.verticalCenter }
                                Text {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: Store.shortId(p.program)
                                    color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeData
                                    Accessible.name: "Program ID " + p.program
                                }
                                CopyIconButton { theme: p.theme; payload: p.program; what: "short program ID"; anchors.verticalCenter: parent.verticalCenter }
                            }
                            Text {
                                visible: ident.authorIcon
                                width: parent.width
                                text: p.viewing ? "Icon supplied by this third party, not by the deployer." : "Icon supplied by the author of this entry."
                                color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
                            }
                        }
                    }

                    TrustPlate { id: plate; objectName: "trustPlate"; theme: p.theme; width: parent.width; resolved: p.shown; program: p.program }

                    Flow {   // the one gold action, then the quiet one
                        width: parent.width
                        spacing: theme.s3
                        Action {
                            id: copyId
                            objectName: "copyProgramId"
                            property bool copied: false
                            theme: p.theme
                            primary: !copied
                            text: copied ? "Copied" : "Copy program ID"
                            onTriggered: { idBuf.selectAll(); idBuf.copy(); idBuf.deselect(); copied = true; idTimer.restart() }
                            TextEdit { id: idBuf; visible: false; text: p.program }
                            Timer { id: idTimer; interval: 2000; onTriggered: copyId.copied = false }
                        }
                        Action { objectName: "verifyHere"; theme: p.theme; text: "Verify here"; onTriggered: p.showVerify() }
                    }

                    DetailTabs {
                        visible: !p.stacked
                        theme: p.theme
                        width: parent.width
                        model: p.tabModel
                        current: p.tab
                        onPicked: function (id) { p.tab = id }
                    }

                    TabPane {
                        theme: p.theme; key: "overview"; title: "Overview"
                        stacked: p.stacked; current: p.tab; open: p.openSections.overview === true
                        onToggled: p.toggleSection("overview")

                        Text {   // the description on chain: plain text
                            visible: p.entry && p.entry.description !== ""
                            width: Math.min(parent.width, 640)
                            text: p.entry ? p.entry.description : ""
                            color: theme.text
                            font.pixelSize: theme.sizeBody
                            lineHeight: 1.35
                            wrapMode: Text.Wrap
                            textFormat: Text.PlainText
                        }

                        // The listing: the author's text and links, or one honest line about why there are none.
                        Column {
                            id: lst
                            objectName: "listingBlock"
                            width: parent.width
                            spacing: theme.s2
                            readonly property var l: p.listing
                            readonly property bool has: p.listingCid !== ""
                            readonly property bool ok: l !== null && l.status === "available"
                            readonly property string iconNote: ok ? Icons.iconSentence(l.icon_status) : ""
                            readonly property var links: ok ? l.links : []
                            readonly property string said: ok ? Icons.plain(l.description) : ""
                            Text {
                                visible: !lst.has
                                width: Math.min(parent.width, 640)
                                text: "No listing. The author gave this entry no icon, text or links."
                                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
                            }
                            Text {
                                visible: lst.has && lst.l === null && p.icons !== null && !p.icons.unsupported
                                width: Math.min(parent.width, 640)
                                text: "Reading the listing from storage."
                                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
                            }
                            Text {
                                visible: lst.has && (p.icons === null || p.icons.unsupported)
                                width: Math.min(parent.width, 640)
                                text: "This entry names a listing. This version of the module does not read listings."
                                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
                            }
                            Text {   // a failed listing: one fixed sentence. The page and the trust plate carry on
                                objectName: "listingFailure"
                                visible: lst.has && lst.l !== null && !lst.ok
                                width: Math.min(parent.width, 640)
                                text: lst.l !== null && !lst.ok ? Icons.listingSentence(lst.l.status) : ""
                                color: theme.info; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
                            }
                            Text {
                                visible: lst.iconNote !== ""
                                width: Math.min(parent.width, 640)
                                text: lst.iconNote
                                color: theme.info; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
                            }
                            Text {
                                visible: lst.said !== ""
                                width: Math.min(parent.width, 640)
                                text: p.viewing ? "From this third party's listing, not the deployer's" : "From the author's listing"
                                color: theme.text; font.pixelSize: theme.sizeBody; font.weight: Font.DemiBold
                            }
                            Text {
                                visible: lst.said !== ""
                                width: Math.min(parent.width, 640)
                                text: lst.said
                                textFormat: Text.PlainText   // the author's text: line breaks stay, markup is never read
                                color: theme.text; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
                            }
                            Text {
                                visible: lst.links.length > 0
                                width: Math.min(parent.width, 640)
                                topPadding: theme.s2
                                text: "Links from the author"
                                color: theme.text; font.pixelSize: theme.sizeBody; font.weight: Font.DemiBold
                            }
                            // Links are text and host, copyable. They are never opened from here: the host sandbox gives a UI module no safe way to open an
                            // external URL, so the reader copies the address and opens it where they choose.
                            Repeater {
                                model: lst.links
                                delegate: Item {
                                    id: lk
                                    required property var modelData
                                    objectName: "listingLink"
                                    readonly property string url: Icons.plain(modelData.url)
                                    width: lst.width
                                    height: Math.max(lkCol.height, 32) + theme.s2
                                    Column {
                                        id: lkCol
                                        width: parent.width - 32 - theme.s3
                                        spacing: 2
                                        Row {
                                            spacing: theme.s2
                                            width: parent.width
                                            Text {
                                                id: lkLab
                                                width: Math.min(implicitWidth, parent.width)
                                                elide: Text.ElideRight
                                                textFormat: Text.PlainText
                                                text: Icons.plain(lk.modelData.label)
                                                color: theme.text; font.pixelSize: theme.sizeBody
                                            }
                                            Text {
                                                visible: lkLab.width + implicitWidth + theme.s2 <= parent.width
                                                textFormat: Text.PlainText
                                                text: Icons.plain(lk.modelData.host)
                                                color: theme.textMuted; font.pixelSize: theme.sizeBody
                                            }
                                        }
                                        TextEdit {
                                            width: parent.width
                                            text: lk.url
                                            readOnly: true
                                            textFormat: TextEdit.PlainText
                                            selectByMouse: true
                                            wrapMode: TextEdit.WrapAnywhere
                                            color: theme.textMuted
                                            font.family: theme.mono; font.pixelSize: theme.sizeSmall
                                            selectionColor: theme.gold; selectedTextColor: theme.goldInk
                                            Accessible.name: "Link " + Icons.plain(lk.modelData.label) + " " + lk.url
                                        }
                                    }
                                    CopyIconButton { x: parent.width - width; theme: p.theme; payload: lk.url; what: "link " + Icons.plain(lk.modelData.label) }
                                }
                            }
                            Text {   // screenshots are metadata only: counted, never drawn
                                visible: lst.ok && lst.l.screenshots > 0
                                width: Math.min(parent.width, 640)
                                text: "The author lists " + (lst.ok ? lst.l.screenshots : 0) + (lst.ok && lst.l.screenshots === 1 ? " screenshot" : " screenshots") + ". They are not shown here."
                                color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
                            }
                        }

                        Flow {   // tags: quiet chips, plain text
                            visible: p.entry && p.entry.tags.length > 0
                            width: parent.width
                            spacing: theme.s2
                            Repeater {
                                model: p.entry ? p.entry.tags : []
                                delegate: Rectangle {
                                    required property string modelData
                                    width: Math.min(tg.implicitWidth + 2 * theme.s2, parent.width)
                                    height: 24
                                    radius: theme.radius
                                    color: "transparent"
                                    border.width: theme.hairline; border.color: theme.edgeStrong
                                    Text {
                                        id: tg
                                        anchors.centerIn: parent
                                        width: Math.min(implicitWidth, parent.width - 2 * theme.s2)
                                        elide: Text.ElideRight
                                        textFormat: Text.PlainText   // chain text
                                        text: parent.modelData
                                        color: theme.textMuted; font.pixelSize: theme.sizeSmall
                                    }
                                }
                            }
                        }

                        Column {   // the honest facts about what the entry holds
                            width: parent.width
                            Field { theme: p.theme; label: "Interface"; value: p.entry ? (p.entry.idl_cid === "" ? "No IDL named" : !p.shown || !p.shown.idl ? "" : p.shown.idl.status === "available" ? "IDL present, and it matches the hash on chain"
                                : p.shown.idl.status === "not-checked" ? "IDL named, not read for this entry" : "IDL named, but not available now") : "" }
                            Field { theme: p.theme; label: "Source archive"; value: p.entry ? (p.entry.source_cid ? "On Logos Storage" : "No archive named") : "" }
                            Field { theme: p.theme; label: "Repository"; value: p.entry ? p.entry.source_url : ""; mono: true }
                            Field { theme: p.theme; label: "Commit"; value: p.entry ? p.entry.source_commit : ""; mono: true }
                        }

                        Item {   // below 880 px the identifiers close the Overview; from 880 px they are the facts column
                            id: factsHome
                            visible: !p.wide
                            width: parent.width
                            height: visible ? facts.height : 0
                        }
                    }

                    TabPane {
                        theme: p.theme; key: "interface"; title: "Interface"
                        stacked: p.stacked; current: p.tab; open: p.openSections.interface === true
                        onToggled: p.toggleSection("interface")
                        IdlPanel { theme: p.theme; width: parent.width; idl: p.shown ? p.shown.idl : null }
                    }

                    TabPane {
                        theme: p.theme; key: "source"; title: "Source and build"
                        stacked: p.stacked; current: p.tab; open: p.openSections.source === true
                        onToggled: p.toggleSection("source")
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
                        Text {
                            width: parent.width
                            text: "Verify on this machine"
                            color: theme.text; font.pixelSize: theme.sizeBody; font.weight: Font.DemiBold
                        }
                        // The same command as the trust plate. The registry shows it and never runs it.
                        CopyBlock {
                            id: verifyBlock
                            objectName: "verifyBlock"
                            theme: p.theme; width: parent.width; primary: false
                            command: "lez-registry verify " + p.program + (p.viewing ? " --third-party " + p.viewing.author : "")
                        }
                        Text {
                            width: parent.width
                            text: "Run it in a terminal. It rebuilds the program from this source with the CLI. A match proves the source builds to the image the loader holds. It does not prove the code is safe."
                            color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
                        }
                    }

                    TabPane {
                        theme: p.theme; key: "versions"; title: "Versions"
                        stacked: p.stacked; current: p.tab; open: p.openSections.versions === true
                        onToggled: p.toggleSection("versions")
                        Text {
                            objectName: "currentVersion"
                            width: Math.min(parent.width, 640)
                            text: p.entry ? "Current version " + p.entry.version + ", registered " + Store.stamp(p.entry.registered_at_ms) + ", revision " + p.entry.revision
                                + ". Last updated " + Store.stamp(p.entry.updated_at_ms) + "." : ""
                            textFormat: Text.PlainText   // chain text
                            color: theme.text; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
                        }
                        Text {
                            width: Math.min(parent.width, 640)
                            text: "The registry keeps only the current version of an entry. Earlier versions are not kept, so there is no history to show."
                            color: theme.textMuted; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap
                        }
                    }

                    TabPane {
                        theme: p.theme; key: "registrations"; title: "Registrations"; count: p.resolved ? "(" + p.regTotal + ")" : ""
                        stacked: p.stacked; current: p.tab; open: p.openSections.registrations === true
                        onToggled: p.toggleSection("registrations")
                        RegistrationsList {
                            id: regs
                            theme: p.theme
                            deployer: p.resolved ? p.resolved.entry : null
                            deployerVerdict: p.resolved && p.resolved.label && typeof p.resolved.label.verdict === "string" ? p.resolved.label.verdict : ""
                            deployerFromCache: p.resolved !== null && p.resolved.source !== null && typeof p.resolved.source === "object"
                            others: p.thirdParty
                            expected: p.resolved ? p.resolved.third_party_count : 0
                            failed: p.tpListFailed
                            viewing: p.viewing
                            marks: p.rowMarks
                            icons: p.icons
                            active: p.regActive
                            onOpened: function (e) { p.viewing = e; scroll.contentY = 0 }
                            onOpenedDeployer: p.viewing = null
                        }
                    }
                }

                Item {   // facts column (from 880 px)
                    id: side
                    visible: p.wide
                    x: main.width + body.gap
                    width: body.factsW
                    height: p.wide ? facts.height : 0
                    FactsPanel {
                        id: facts
                        theme: p.theme
                        parent: p.wide ? side : factsHome
                        entry: p.entry
                        headerImmutable: p.resolved !== null && p.resolved.header_immutable === true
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
