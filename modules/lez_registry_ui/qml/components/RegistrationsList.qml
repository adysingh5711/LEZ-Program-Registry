// The Registrations tab: every entry that describes this program. The deployer's entry first (when there is one), then the descriptions
// by others, newest registration first (the rule is printed). Anyone may describe any program, so each other description is a claim by
// its author: it shows its own verdict (ADR-26: read for that author, never the deployer's), its own icon at 40 px with "Claim by ..."
// beside it, and what differs from the deployer entry, stated plainly. No score, no vote, no ranking.
// Opening a row is the page's existing third-party view: this component only says which entry was chosen.
// `marks` maps an author to a verdict name, or "failed" when the core could not answer; a missing author is still being read.
import QtQuick
import "../Store.js" as Store

Column {
    id: list
    required property QtObject theme
    property var deployer: null          // the deployer's entry, or null
    property string deployerVerdict: ""  // "" when the core sent none (older core)
    property bool deployerFromCache: false
    property var others: []              // the third-party entries as read
    property int expected: 0             // how many the program header says exist
    property bool failed: false          // the third-party list could not be read
    property var viewing: null           // the entry open on the page, or null for the deployer's
    property var marks: ({})
    property var icons: null             // an IconLoader, or null
    property bool active: false          // the tab is shown: icons are asked only then
    signal opened(var entry)
    signal openedDeployer()

    readonly property var sorted: others.slice().sort(function (a, b) {
        var d = (b.registered_at_ms || 0) - (a.registered_at_ms || 0)
        return d !== 0 ? d : (a.author < b.author ? -1 : a.author > b.author ? 1 : 0)
    })
    readonly property var rows: (deployer ? [deployer] : []).concat(sorted)
    readonly property int total: (deployer ? 1 : 0) + Math.max(expected, others.length)
    width: parent ? parent.width : 0
    spacing: theme.s3

    function differs(e) {
        if (!deployer) return "There is no deployer entry to compare with."
        var d = []
        if (e.name !== deployer.name) d.push("name")
        if (e.version !== deployer.version) d.push("version")
        if ((e.tags || []).join("\n") !== (deployer.tags || []).join("\n")) d.push("tags")
        if (e.description !== deployer.description) d.push("description")
        if (e.image_id !== deployer.image_id) d.push("image ID")
        return d.length === 0 ? "Same name, version, tags, description and image ID as the deployer entry."
            : "Differs from the deployer entry in: " + d.join(", ") + "."
    }

    Text {
        width: Math.min(parent.width, 640)
        text: "Anyone can describe any program. Entries by others are claims by their authors. They are not reviews, and the registry does not check them."
        color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
    }
    Text {
        width: parent.width
        text: list.rows.length === 0 ? "" : list.rows.length + (list.rows.length === 1 ? " entry" : " entries") + " described here. The deployer's entry comes first, then the others by registration time, newest first."
        visible: text !== ""
        color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
    }
    Text {
        visible: list.failed
        width: parent.width
        text: "The other descriptions could not be read."
        color: theme.info; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
    }
    Text {
        visible: !list.failed && list.rows.length === 0 && list.expected === 0
        width: parent.width
        text: "No one else has described this program, and there is no deployer entry."
        color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
    }
    Text {
        visible: !list.failed && list.deployer !== null && list.others.length === 0 && list.expected === 0
        width: parent.width
        text: "No one else has described this program."
        color: theme.textMuted; font.pixelSize: theme.sizeBody; wrapMode: Text.Wrap
    }

    Column {
        width: parent.width
        Repeater {
            model: list.rows
            delegate: Item {
                id: rw
                required property var modelData
                readonly property bool dep: modelData.kind === "deployer"
                objectName: dep ? "deployerRow" : "thirdPartyRow"
                readonly property bool open: dep ? list.viewing === null : list.viewing !== null && list.viewing.author === modelData.author   // by author: a model object is not identical to the one in `viewing`
                readonly property string cid: modelData.listing_cid ? modelData.listing_cid : ""
                readonly property var listing: { if (!list.icons || cid === "") return null; list.icons.version; return list.icons.peek(cid) }
                readonly property var icon: listing ? listing.icon : null
                readonly property string verdict: dep ? list.deployerVerdict : (list.marks[modelData.author] || "")
                readonly property bool known: verdict !== "" && verdict !== "failed" && verdict !== "skipped"
                readonly property string verdictText: dep ? (verdict === "" ? "Verdict not sent by this core" : Store.verdictWord(Store.verdictOf({ verdict: verdict }), list.deployerFromCache))
                    : verdict === "" ? "Reading its verdict" : verdict === "failed" ? "Verdict not checked here" : verdict === "skipped" ? "Open it to see its verdict" : Store.verdictWord(Store.verdictOf({ verdict: verdict }), false)
                readonly property bool want: list.active && cid !== "" && list.icons !== null
                function ask() { if (want) list.icons.request(modelData, list.icons.cardSize) }
                onWantChanged: ask()
                Component.onCompleted: ask()
                Component.onDestruction: if (list.icons && cid !== "") list.icons.release(cid)
                function openIt() { if (dep) list.openedDeployer(); else list.opened(modelData) }

                width: list.width
                height: col.height + 2 * theme.s3
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: (open ? "Open: " : "Open ") + modelData.name + " " + modelData.version + " by " + modelData.author_label + ", " + (dep ? "deployer entry" : "third-party entry") + ", " + verdictText
                Accessible.onPressAction: rw.openIt()
                Keys.onReturnPressed: rw.openIt()
                Keys.onSpacePressed: rw.openIt()

                Rectangle { anchors.fill: parent; color: rw.open ? theme.rowSelected : "transparent" }   // the one fill: hover draws an outline lozenge only
                Rectangle {   // lozenge in the page margin: gold when this entry is open, an outline in textMuted on hover
                    visible: rw.open || rowHover.hovered
                    x: -theme.s3; width: 8; height: 8; anchors.verticalCenter: parent.verticalCenter; rotation: 45
                    color: rw.open ? theme.gold : "transparent"
                    border.width: rw.open ? 0 : theme.hairline; border.color: theme.textMuted
                }
                HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { rw.forceActiveFocus(); rw.openIt() } }
                Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }

                // The tile is the author's icon when this entry's listing has a valid one, else the program mark. It sits with "Claim by ..." and the kind word.
                ProgramIcon { x: theme.s2; y: theme.s3; theme: list.theme; program: modelData.program; icon: rw.icon; size: 40; decorative: true }
                Column {
                    id: col
                    x: theme.s2 + 40 + theme.s3; y: theme.s3
                    width: parent.width - x - theme.s2
                    spacing: theme.s1
                    Row {
                        spacing: theme.s2
                        width: parent.width
                        Text {
                            id: nm
                            width: Math.min(implicitWidth, parent.width - ver.implicitWidth - theme.s2)
                            elide: Text.ElideRight
                            textFormat: Text.PlainText   // chain text
                            text: rw.modelData.name
                            color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold
                            font.features: ["lnum"]
                        }
                        Text {
                            id: ver
                            y: nm.baselineOffset - baselineOffset
                            textFormat: Text.PlainText
                            text: rw.modelData.version
                            color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeSmall
                        }
                    }
                    Row {
                        spacing: theme.s2
                        width: parent.width
                        KindBadge { id: kb; theme: list.theme; kind: rw.modelData.kind }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            width: Math.min(implicitWidth, parent.width - kb.width - theme.s2)
                            elide: Text.ElideRight
                            textFormat: Text.PlainText
                            text: rw.dep ? "by " + rw.modelData.author_label : "Claim by " + rw.modelData.author_label
                            color: theme.text; font.pixelSize: theme.sizeBody
                        }
                    }
                    TrustSeal {   // its own verdict. A cache answer for the deployer's row is neutral, as on the plate
                        visible: rw.known
                        theme: list.theme
                        verdict: rw.known ? rw.verdict : "unverified"
                        neutral: rw.dep && list.deployerFromCache
                        size: theme.sealSm
                        showLabel: true
                        label: rw.verdictText
                        decorative: true
                    }
                    Text {
                        visible: !rw.known
                        width: parent.width
                        text: rw.verdictText
                        color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
                    }
                    Text {
                        width: parent.width
                        text: "Registered " + Store.stamp(rw.modelData.registered_at_ms)
                        color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
                    }
                    Text {
                        visible: !rw.dep
                        width: parent.width
                        text: list.differs(rw.modelData) + (rw.cid !== "" ? " It names a listing." : "")
                        color: theme.textMuted; font.pixelSize: theme.sizeSmall; wrapMode: Text.Wrap
                    }
                }
                Rectangle {   // keyboard focus ring, inset
                    visible: rw.activeFocus && list.theme.keyNav
                    anchors.fill: parent; anchors.margins: 2
                    color: "transparent"; border.width: 2; border.color: theme.goldBright; radius: theme.radius
                }
            }
        }
    }
}
