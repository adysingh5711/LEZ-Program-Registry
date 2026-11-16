// Settings: endpoints, registry ID, trusted publishers, network toggles. Reads and writes through the funnel
// (`getConfig` / `setConfig`); the core validates and refuses bad values, and its message is shown as is.
import QtQuick
import "components"

Item {
    id: p
    required property Theme theme
    required property var core
    property string error: ""
    property string saved: ""            // path of the config file after a successful save
    property string configPath: ""
    property var publishers: []          // draft list of base58 account IDs; written on Save
    property string addError: ""
    property bool loaded: false
    property string savedDraft: ""         // the draft as last read from the core; a difference means unsaved changes
    readonly property string draft: JSON.stringify([sequencer.text.trim(), ctl.text.trim(), ctlDir.text.trim(), registry.text.trim(),
        git.checked, crates.checked, image.checked, publishers])
    readonly property bool dirty: loaded && draft !== savedDraft
    readonly property var idPattern: /^[1-9A-HJ-NP-Za-km-z]{32,44}$/

    function apply(r) {
        var c = r.config
        sequencer.text = c.sequencer_url
        ctl.text = c.storage_ctl || ""
        ctlDir.text = c.storage_ctl_dir || ""
        registry.text = c.registry_id
        git.checked = c.allow_git
        crates.checked = c.allow_crates_io
        image.checked = c.allow_image_pull
        publishers = (c.trusted_publishers || []).slice()
        configPath = r.config_path || ""
        loaded = true
        savedDraft = draft
    }
    function load() {
        error = ""; saved = ""
        core("getConfig", {}, function (r) { if (typeof r === "string") error = r; else apply(r) })
    }
    function save() {
        error = ""; saved = ""
        core("setConfig", {
            sequencer_url: sequencer.text.trim(), storage_ctl: ctl.text.trim() || null, storage_ctl_dir: ctlDir.text.trim() || null,
            registry_id: registry.text.trim(), allow_git: git.checked, allow_crates_io: crates.checked, allow_image_pull: image.checked,
            trusted_publishers: publishers
        }, function (r) {
            if (typeof r === "string") { error = r; return }
            apply(r)
            saved = "Saved"
            clear.restart()
        })
    }
    // A path may break after any "/" (zero-width space), so a long one wraps by segment.
    function wrapPath(s) { return s.replace(/\//g, "/\u200b") }
    function addPublisher() {
        var id = adder.text.trim()
        if (!idPattern.test(id)) { addError = "That is not an account ID (32 bytes in base58)."; return }
        addError = ""
        if (publishers.indexOf(id) < 0) publishers = publishers.concat([id])
        adder.text = ""
    }
    Component.onCompleted: load()
    // The file can change while the app runs (the CLI writes it too): read it again on every visit, unless there are unsaved edits.
    // Seen in Basecamp: a form read before the file existed showed "Not set" while the registry view read the live chain.
    onVisibleChanged: if (visible && !dirty) load()
    Timer { id: clear; interval: 2000; onTriggered: p.saved = "" }

    Rectangle { anchors.fill: parent; color: theme.panel }

    Flickable {
        id: scroll
        anchors.fill: parent
        contentWidth: width
        contentHeight: body.height + 2 * theme.s6
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: body
            x: Math.max(theme.s5, (scroll.width - width) / 2)
            y: theme.s6
            width: Math.min(theme.contentMax, scroll.width - 2 * theme.s5)
            spacing: theme.s2

            Text { text: "Settings"; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH1; font.weight: Font.DemiBold }
            Text {
                visible: p.configPath !== ""
                width: parent.width
                text: "Stored in " + p.wrapPath(p.configPath)
                textFormat: Text.PlainText
                color: theme.textMuted
                font.family: theme.mono
                font.pixelSize: theme.sizeSmall
                wrapMode: Text.WrapAtWordBoundaryOrAnywhere
                Accessible.name: "Settings are stored in " + p.configPath
            }
            Text { text: "Endpoints"; topPadding: theme.s4; bottomPadding: theme.s1; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Column {
                width: parent.width
                FormRow { theme: p.theme; label: "Sequencer URL"
                    note: p.loaded && sequencer.text.trim() === "" ? "Not set. The example shown is not saved. Set a URL to read the chain." : ""
                    Input { id: sequencer; theme: p.theme; width: parent.width; name: "Sequencer URL"; placeholder: "Example: http://127.0.0.1:3040"; mono: true; onAccepted: p.save() } }
                FormRow { theme: p.theme; label: "Storage client"
                    note: p.loaded && ctl.text.trim() === "" ? "Not set. Default: logosctl on your PATH." : ""
                    Input { id: ctl; theme: p.theme; width: parent.width; name: "Storage client path"; placeholder: "Default: logosctl"; mono: true; onAccepted: p.save() } }
                FormRow { theme: p.theme; label: "Storage config folder"
                    note: p.loaded && ctlDir.text.trim() === "" ? "Not set. Default: the storage client's own folder." : ""
                    Input { id: ctlDir; theme: p.theme; width: parent.width; name: "Storage config folder"; placeholder: "Default: the client's folder"; mono: true; onAccepted: p.save() } }
                FormRow { theme: p.theme; label: "Registry ID"
                    note: p.loaded && registry.text.trim() === "" ? "Not set. The registry cannot be read without it." : ""
                    Input { id: registry; theme: p.theme; width: parent.width; name: "Registry ID"; placeholder: "Example: a base58 account ID"; mono: true; onAccepted: p.save() } }
            }

            Text { text: "Optional network use"; topPadding: theme.s5; bottomPadding: theme.s1; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Text {
                width: Math.min(parent.width, 640)
                text: "All off by default. They apply to verification builds run from the CLI, which reads this file."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
            }
            Column {
                width: parent.width
                FormRow { theme: p.theme; label: "Git forge"; Toggle { id: git; theme: p.theme; text: "Allow cloning the source repository" } }
                FormRow { theme: p.theme; label: "crates.io"; Toggle { id: crates; theme: p.theme; text: "Allow downloading Rust dependencies" } }
                FormRow { theme: p.theme; label: "Builder image"; Toggle { id: image; theme: p.theme; text: "Allow pulling the builder image" } }
            }

            Text { text: "Trusted publishers"; topPadding: theme.s5; bottomPadding: theme.s1; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            Text {
                width: Math.min(parent.width, 640)
                text: "Accounts you choose to trust. The list lives in your own config file and is never sent anywhere."
                color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
            }
            Text { visible: p.publishers.length === 0; text: "No trusted publishers."; topPadding: theme.s2; color: theme.textMuted; font.pixelSize: theme.sizeBody }
            Column {
                width: parent.width
                Repeater {
                    model: p.publishers
                    delegate: Item {
                        id: pub
                        required property string modelData
                        width: body.width
                        height: theme.rowHeight - theme.s2
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
                        TextEdit {
                            anchors { left: parent.left; right: rm.left; rightMargin: theme.s3; verticalCenter: parent.verticalCenter }
                            text: pub.modelData
                            readOnly: true
                            selectByMouse: true
                            textFormat: TextEdit.PlainText
                            wrapMode: TextEdit.WrapAnywhere
                            color: theme.text
                            font.family: theme.mono
                            font.pixelSize: theme.sizeData
                            selectionColor: theme.gold
                            selectedTextColor: theme.goldInk
                        }
                        Action {
                            id: rm
                            theme: p.theme
                            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                            text: "Remove"
                            Accessible.name: "Remove " + pub.modelData
                            onTriggered: p.publishers = p.publishers.filter(function (x) { return x !== pub.modelData })
                        }
                    }
                }
            }
            Item {
                width: parent.width
                height: theme.controlHeight + theme.s3 * 2
                Input {
                    id: adder
                    theme: p.theme
                    anchors { left: parent.left; right: addBtn.left; rightMargin: theme.s3; verticalCenter: parent.verticalCenter }
                    name: "Account ID to trust"
                    placeholder: "Paste an account ID"
                    mono: true
                    onAccepted: p.addPublisher()
                }
                Action { id: addBtn; theme: p.theme; anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: "Trust this account"; onTriggered: p.addPublisher() }
            }
            Text { visible: p.addError !== ""; text: p.addError; textFormat: Text.PlainText; color: theme.danger; font.pixelSize: theme.sizeBody }

            Flow {   // wraps under the buttons on a narrow panel
                width: parent.width
                topPadding: theme.s5
                spacing: theme.s3
                Action { theme: p.theme; primary: true; text: "Save settings"; onTriggered: p.save() }
                Action { theme: p.theme; text: "Discard changes"; onTriggered: p.load() }
                Row {   // one status at a time, always a mark and words: unsaved edits, or the 2 s confirmation after Save
                    visible: p.dirty || p.saved !== ""
                    height: theme.controlHeight
                    spacing: theme.s2
                    Accessible.role: Accessible.StaticText
                    Accessible.name: p.dirty ? "Unsaved changes" : p.saved
                    Mark { theme: p.theme; size: 12; variant: p.dirty ? "ring" : "disc"; tone: p.dirty ? theme.caution : theme.ok; anchors.verticalCenter: parent.verticalCenter }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: p.dirty ? "Unsaved changes" : p.saved; color: p.dirty ? theme.caution : theme.ok; font.pixelSize: theme.sizeBody }
                }
            }
            Text { visible: p.error !== ""; width: parent.width; text: p.error; textFormat: Text.PlainText; color: theme.danger; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap; topPadding: theme.s2 }
        }
    }
}
