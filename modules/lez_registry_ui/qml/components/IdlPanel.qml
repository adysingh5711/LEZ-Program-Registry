// The program's IDL, or why it is not available. Never hides anything else: it only draws its own box.
// `idl` is the core's { status, idl?, reason? } (status: available, unresolvable, hash-mismatch, parse-error, not-configured).
import QtQuick

Item {
    id: ip
    required property QtObject theme
    property var idl: null
    property bool expanded: false
    readonly property bool available: idl !== null && idl.status === "available"
    readonly property bool unchecked: idl !== null && idl.status === "not-checked"   // a third-party entry: its IDL was not read
    readonly property string reason: !idl ? "no reply" : idl.reason ? idl.reason : idl.status
    readonly property int collapsedMax: 320
    // Plain sentence for each state the core reports, then the core's own reason as the technical line.
    readonly property string plain: !idl ? "The state of the IDL was not reported."
        : idl.status === "parse-error" ? "The IDL file for this entry is not a valid IDL."
        : idl.status === "hash-mismatch" ? "The IDL file does not match the hash this entry recorded on chain, so it is not shown."
        : idl.status === "unresolvable" ? "The IDL file could not be fetched from the storage node."
        : idl.status === "not-configured" ? "No storage client is set up on this machine, so the IDL was not fetched."
        : unchecked ? "The interface file of an author's entry is not read here. Its CID and hash are under Source and build."
        : "The IDL could not be shown."
    // The instruction list: names and arguments from validated fields only. A name must be a plain identifier and a type a
    // plain type name (or { defined: identifier }); anything else is left out and counted, never drawn. The JSON below has it all.
    readonly property var instructionList: {
        if (!available || !idl.idl || typeof idl.idl !== "object") return { rows: [], skipped: 0, total: 0 }
        var src = Array.isArray(idl.idl.instructions) ? idl.idl.instructions : Array.isArray(idl.idl.messages) ? idl.idl.messages : []
        var ident = /^[A-Za-z_][A-Za-z0-9_]{0,63}$/, ty = /^[A-Za-z0-9_]{1,32}$/, rows = [], skipped = 0
        for (var i = 0; i < src.length; i++) {
            var ins = src[i]
            if (!ins || typeof ins.name !== "string" || !ident.test(ins.name)) { skipped++; continue }
            var list = Array.isArray(ins.args) ? ins.args : Array.isArray(ins.fields) ? ins.fields : [], args = []
            for (var j = 0; j < list.length; j++) {
                var a = list[j]
                if (!a || typeof a.name !== "string" || !ident.test(a.name)) continue
                var t = typeof a.type === "string" ? a.type : a.type && typeof a.type.defined === "string" ? a.type.defined : ""
                args.push(ty.test(t) ? a.name + ": " + t : a.name)
            }
            rows.push({ name: ins.name, args: args.join(", ") })
        }
        return { rows: rows, skipped: skipped, total: src.length }
    }
    readonly property int listMax: 8
    implicitHeight: available ? view.height : gone.height
    Accessible.role: Accessible.StaticText
    Accessible.name: available ? "IDL" : unchecked ? "IDL not checked for this entry" : "IDL unavailable. " + plain + " " + reason

    // Available: formatted JSON as plain text, collapsed past collapsedMax with an explicit control.
    Column {
        id: view
        visible: ip.available
        width: parent.width
        spacing: theme.s2
        Column {   // instruction names and arguments, above the raw JSON
            visible: ip.instructionList.total > 0
            width: parent.width
            Repeater {
                model: ip.instructionList.rows.slice(0, ip.listMax)
                delegate: Item {
                    required property var modelData
                    width: parent.width
                    height: nm.height + (ar.visible ? ar.height : 0) + 2 * theme.s2
                    Text { id: nm; y: theme.s2; width: parent.width; text: modelData.name; textFormat: Text.PlainText; wrapMode: Text.WrapAnywhere
                        color: theme.text; font.family: theme.mono; font.pixelSize: theme.sizeData; font.weight: Font.DemiBold }
                    Text { id: ar; visible: modelData.args !== ""; y: theme.s2 + nm.height; width: parent.width; text: modelData.args; textFormat: Text.PlainText
                        wrapMode: Text.Wrap; color: theme.textMuted; font.family: theme.mono; font.pixelSize: theme.sizeData }
                    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
                }
            }
            Text {
                visible: ip.instructionList.rows.length > ip.listMax || ip.instructionList.skipped > 0
                width: parent.width
                topPadding: theme.s2
                wrapMode: Text.Wrap
                color: theme.textMuted; font.pixelSize: theme.sizeSmall
                text: (ip.instructionList.rows.length > ip.listMax ? (ip.instructionList.rows.length - ip.listMax) + " more in the IDL below. " : "")
                    + (ip.instructionList.skipped > 0 ? ip.instructionList.skipped + (ip.instructionList.skipped === 1 ? " entry has" : " entries have") + " a name this view does not draw. It is in the IDL below." : "")
            }
        }
        Rectangle {
            width: parent.width
            height: ip.expanded ? json.height + 2 * theme.s3 : Math.min(json.height + 2 * theme.s3, ip.collapsedMax)
            radius: theme.radius
            color: theme.raised
            clip: true
            TextEdit {
                id: json
                x: theme.s4; y: theme.s3
                width: parent.width - 2 * theme.s4
                text: ip.available ? JSON.stringify(ip.idl.idl, null, 2) : ""
                readOnly: true
                selectByMouse: true
                textFormat: TextEdit.PlainText
                wrapMode: TextEdit.WrapAnywhere
                color: theme.text
                font.family: theme.mono
                font.pixelSize: theme.sizeData
                selectionColor: theme.gold
                selectedTextColor: theme.goldInk
                Accessible.name: "IDL JSON"
            }
            Rectangle {   // fade: the collapsed block ends in a soft edge, never a half-cut line
                visible: !ip.expanded && json.height + 2 * theme.s3 > ip.collapsedMax
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                height: theme.s6
                gradient: Gradient {
                    GradientStop { position: 0; color: Qt.alpha(theme.raised, 0) }
                    GradientStop { position: 1; color: theme.raised }
                }
            }
        }
        Row {
            spacing: theme.s2
            Action {
                visible: json.height + 2 * theme.s3 > ip.collapsedMax
                theme: ip.theme
                text: ip.expanded ? "Show less" : "Show the full IDL"
                onTriggered: ip.expanded = !ip.expanded
            }
            CopyIconButton { theme: ip.theme; payload: ip.available ? JSON.stringify(ip.idl.idl, null, 2) : ""; what: "IDL"; noteRight: true }
        }
    }

    // Unavailable: the lattice behind a title and one line (pattern rule 3), info colour: not a trust failure.
    Rectangle {
        id: gone
        visible: !ip.available
        width: parent.width
        height: Math.max(128, goneCol.height + 2 * theme.s4)
        radius: theme.radius
        color: theme.raised
        border.width: 1
        border.color: theme.edge
        clip: true
        Image { anchors.fill: parent; source: ip.theme.patternLattice; fillMode: Image.Tile; opacity: ip.theme.patternEmpty }
        Column {
            id: goneCol
            anchors.centerIn: parent
            width: parent.width - 2 * theme.s5
            spacing: theme.s2
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: theme.s2
                Mark { theme: ip.theme; variant: "alert"; tone: theme.info; size: 18; anchors.verticalCenter: parent.verticalCenter }
                Text { text: ip.unchecked ? "Not checked for this entry" : "IDL unavailable"; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            }
            Text {
                width: parent.width
                text: ip.plain
                color: theme.text
                font.pixelSize: theme.sizeBody
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
            }
            Text {   // the core's own reason, second: technical text from the core or the storage node
                visible: !ip.unchecked
                width: parent.width
                text: ip.reason
                color: theme.textMuted
                font.family: theme.mono
                font.pixelSize: theme.sizeData
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
                maximumLineCount: 3
                elide: Text.ElideRight
                textFormat: Text.PlainText
            }
        }
    }
}
