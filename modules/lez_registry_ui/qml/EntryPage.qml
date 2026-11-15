// Entry detail: every entry field, the trust label, third-party entries, source and build fields and the
// copyable verify command. Reads through the funnel in Main.qml (`core`). Facts only: no score, no ranking.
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

    property var resolved: null           // the resolveProgram reply
    property var thirdParty: []
    property var mark: null               // localMark reply's mark: set only when the core confirms it against the live image
    property bool loading: false
    property string error: ""
    property int seq: 0
    readonly property var entry: resolved ? resolved.entry : null
    readonly property var label: resolved ? resolved.label : null

    function stamp(ms) { return ms ? new Date(ms).toISOString().slice(0, 16).replace("T", " ") + " UTC" : "" }
    function load() {
        resolved = null
        thirdParty = []
        mark = null
        error = ""
        if (program === "") return
        var mine = ++seq
        loading = true
        core("resolveProgram", { program: program }, function (r) {
            if (mine !== seq) return
            loading = false
            if (typeof r === "string") { error = r; return }
            resolved = r
            if (r.entry !== null)
                core("localMark", { program: program }, function (m) {
                    if (mine === seq && typeof m !== "string") mark = m.mark
                })
            if (r.third_party_count > 0)
                core("thirdPartyEntries", { program: program }, function (t) {
                    if (mine === seq && typeof t !== "string") thirdParty = t.entries || []
                })
        })
    }
    onProgramChanged: load()
    Keys.onEscapePressed: if (showBack) back()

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

    EmptyState {
        visible: p.program === "" || (!p.loading && p.error === "" && p.resolved !== null && p.entry === null)
        theme: p.theme
        anchors.fill: parent
        title: p.program === "" ? "Choose a program" : "No registry entry"
        line: p.program === "" ? "Its entry, source and build details appear here."
            : p.resolved && p.resolved.unsupported_layout !== null ? "The registry account uses layout " + p.resolved.unsupported_layout + ", which this client does not read."
            : "Nothing is registered for this program ID. Anyone may add a third-party entry."
    }

    Text {
        visible: p.loading
        anchors.centerIn: parent
        text: "Reading the chain"
        color: theme.textMuted
        font.pixelSize: theme.sizeBody
    }

    Column {
        visible: p.error !== ""
        anchors.centerIn: parent
        spacing: theme.s3
        Text { text: p.error; textFormat: Text.PlainText; color: theme.danger; font.pixelSize: theme.sizeBody; width: Math.min(p.width - 2 * theme.s6, 520); wrapMode: Text.Wrap }
        Action { theme: p.theme; text: "Retry"; onTriggered: p.load() }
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

            // The trust label: the core's fields, drawn as mark plus word. Rendered, never recomputed (ADR-24).
            Flow {
                width: parent.width
                spacing: theme.s2
                KindBadge { theme: p.theme; kind: p.entry ? p.entry.kind : "deployer" }
                FreshnessBadge { theme: p.theme; freshness: p.resolved ? p.resolved.freshness : "unknown"; source: p.resolved ? p.resolved.source : "live" }
                Badge {
                    theme: p.theme
                    label: p.label && p.label.verified ? "Verified match" : "Not verified on this machine"
                    variant: p.label && p.label.verified ? "check" : "dash"
                    tone: p.label && p.label.verified ? theme.ok : theme.textMuted
                    wash: p.label && p.label.verified ? theme.okWash : Qt.alpha(theme.textMuted, 0.14)
                }
                Badge {
                    theme: p.theme
                    readonly property bool ok: p.resolved && p.resolved.idl && p.resolved.idl.status === "available"
                    label: ok ? "IDL available" : "IDL unavailable"
                    variant: ok ? "open" : "dash"
                    tone: ok ? theme.textMuted : theme.info
                    wash: ok ? Qt.alpha(theme.textMuted, 0.14) : theme.infoWash
                }
                Badge { visible: p.resolved && p.resolved.header_immutable === true; theme: p.theme; label: "Header immutable" }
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

            Text { text: "Details"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Column {
                width: parent.width
                Field { theme: p.theme; label: "Author"; value: p.entry ? p.entry.author_label : "" }
                Field { theme: p.theme; label: "Author account"; value: p.entry ? p.entry.author : ""; mono: true }
                Field { theme: p.theme; label: "Kind"; value: p.entry ? (p.entry.kind === "deployer" ? "Deployer entry" : "Third-party entry") : "" }
                Field { theme: p.theme; label: "Program ID"; value: p.entry ? p.entry.program : ""; mono: true }
                Field { theme: p.theme; label: "Image ID"; value: p.entry ? p.entry.image_id : ""; mono: true }
                Field { theme: p.theme; label: "Registered"; value: p.entry ? p.stamp(p.entry.registered_at_ms) : ""; mono: true }
                Field { theme: p.theme; label: "Updated"; value: p.entry ? p.stamp(p.entry.updated_at_ms) + "  (revision " + p.entry.revision + ")" : ""; mono: true }
            }

            Text { text: "Source and build"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Column {
                width: parent.width
                Field { theme: p.theme; label: "Repository"; value: p.entry ? p.entry.source_url : ""; mono: true }
                Field { theme: p.theme; label: "Commit"; value: p.entry ? p.entry.source_commit : ""; mono: true }
                Field { theme: p.theme; label: "Source archive"; value: p.entry && p.entry.source_cid ? p.entry.source_cid : ""; mono: true }
                Field { theme: p.theme; label: "Archive SHA-256"; value: p.entry && p.entry.source_sha256 ? p.entry.source_sha256 : ""; mono: true }
                Field { theme: p.theme; label: "Builder"; value: p.entry ? p.entry.build.builder : ""; mono: true }
                Field { theme: p.theme; label: "Manifest path"; value: p.entry ? p.entry.build.manifest_path : ""; mono: true }
                Field { theme: p.theme; label: "Binary"; value: p.entry ? p.entry.build.bin : ""; mono: true }
                Field { theme: p.theme; label: "Features"; value: p.entry ? p.entry.build.features : ""; mono: true }
                Field { theme: p.theme; label: "Locked build"; value: p.entry ? (p.entry.build.locked ? "yes" : "no") : "" }
                Field { theme: p.theme; label: "IDL CID"; value: p.entry ? p.entry.idl_cid : ""; mono: true }
                Field { theme: p.theme; label: "IDL SHA-256"; value: p.entry ? p.entry.idl_sha256 : ""; mono: true }
            }

            Row {   // the count is set in the sans: the display face has old-style numerals that read as letters
                spacing: theme.s2
                Text { text: "Third-party entries"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
                Text {
                    visible: p.resolved !== null
                    y: theme.s4 + 6
                    text: p.resolved ? "(" + p.resolved.third_party_count + ")" : ""
                    color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeData
                }
            }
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
                        width: body.width
                        height: theme.rowHeight
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
                        Text {
                            id: tpn
                            x: 0; y: 6
                            width: Math.min(implicitWidth, parent.width - kb.width - tpv.implicitWidth - 2 * theme.s3)
                            elide: Text.ElideRight
                            textFormat: Text.PlainText
                            text: tp.modelData.name
                            color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold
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
                    }
                }
            }

            Text { text: "Interface (IDL)"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            IdlPanel { theme: p.theme; width: parent.width; idl: p.resolved ? p.resolved.idl : null }

            Text { text: "Verify this program"; topPadding: theme.s4; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Text {
                width: Math.min(parent.width, 640)
                text: "Verification rebuilds the program from its source with the CLI. A match proves the source builds to the image the loader holds. It does not prove the code is safe."
                color: theme.textMuted
                font.pixelSize: theme.sizeBody
                wrapMode: Text.Wrap
            }
            Row {
                visible: p.mark !== null
                width: parent.width
                spacing: theme.s4
                TrustSeal { id: seal; theme: p.theme; verdict: "match"; size: theme.sealLg; label: "Verified match on this machine"; anchors.verticalCenter: parent.verticalCenter }
                Column {
                    width: parent.width - seal.width - theme.s4
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: theme.s1
                    Text { text: "Verified match"; color: theme.ok; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
                    Text {
                        width: parent.width
                        text: p.mark ? "Rebuilt on this machine from commit " + p.mark.commit.slice(0, 12) + " with " + p.mark.builder + ", on "
                            + new Date(p.mark.at_ms).toISOString().slice(0, 10) + ". The image ID equals the one the loader holds now." : ""
                        color: theme.textMuted
                        font.pixelSize: theme.sizeBody
                        wrapMode: Text.Wrap
                        textFormat: Text.PlainText
                    }
                }
            }
            Text { visible: p.mark === null; text: "Not verified on this machine."; color: theme.textMuted; font.pixelSize: theme.sizeBody }
            CopyBlock { theme: p.theme; width: parent.width; command: "lez-registry verify " + p.program }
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
