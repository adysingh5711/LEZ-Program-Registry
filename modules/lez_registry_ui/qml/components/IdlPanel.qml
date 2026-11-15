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
    implicitHeight: available ? view.height : gone.height
    Accessible.role: Accessible.StaticText
    Accessible.name: available ? "IDL" : unchecked ? "IDL not checked for this entry" : "IDL unavailable (" + reason + ")"

    // Available: formatted JSON as plain text, collapsed past collapsedMax with an explicit control.
    Column {
        id: view
        visible: ip.available
        width: parent.width
        spacing: theme.s2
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
                Mark { theme: ip.theme; variant: "dash"; tone: theme.info; size: 18; anchors.verticalCenter: parent.verticalCenter }
                Text { text: ip.unchecked ? "Not checked for this entry" : "IDL unavailable"; color: theme.text; font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold }
            }
            Text {
                width: parent.width
                text: ip.unchecked ? "The interface file of an author's entry is not read here. Its CID and hash are under Source and build." : "(" + ip.reason + ")"
                color: theme.textMuted
                font.pixelSize: theme.sizeBody
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
                maximumLineCount: ip.unchecked ? 6 : 2
                elide: Text.ElideRight
                textFormat: Text.PlainText
            }
        }
    }
}
