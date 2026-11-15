// A read that failed, in plain words first and the core's own text second.
// `raw` is the core's "error: ..." text (chain and network text: shown as PlainText, never interpreted). The plain sentence
// is chosen by what the text says; anything it does not recognise gets the generic sentence, with the raw text beneath.
// `layout` >= 0 is the unsupported record layout number (not an error text). Buttons: Retry and Open Settings; a
// layout the module does not read has neither, since neither helps.
import QtQuick

Item {
    id: e
    required property QtObject theme
    property string raw: ""
    property int layout: -1
    property string what: "registry"       // the generic sentence: "The registry could not be read."
    signal retried()
    signal openSettings()
    readonly property string kind: layout >= 0 ? "layout"
        : /no sequencer URL is set/i.test(raw) ? "no-url"
        : /unreachable|refused|connect|timed out|timeout|dns|error sending request/i.test(raw) ? "unreachable"
        : "other"
    readonly property string title: kind === "layout" ? "This module is too old for this registry"
        : kind === "no-url" ? "No sequencer URL is set"
        : kind === "unreachable" ? "Cannot reach the sequencer"
        : "The " + what + " could not be read"
    readonly property string sentence: kind === "layout" ? "The registry account uses a newer record layout than this module reads. Update this module to read it."
        : kind === "no-url" ? "Without a sequencer URL nothing can be read from the chain. Set one in Settings."
        : kind === "unreachable" ? "Nothing was read from the chain. Check that the sequencer is running and that its URL in Settings is right, then retry."
        : "Check the sequencer URL in Settings, then retry."
    readonly property string detail: kind === "layout" ? "layout " + layout : raw.replace(/^error:\s*/, "")
    readonly property bool canAct: kind !== "layout"

    Column {
        anchors.centerIn: parent
        width: Math.min(parent.width - 2 * theme.s6, 520)
        spacing: theme.s3
        Row {
            spacing: theme.s2
            Mark { theme: e.theme; variant: "bar-dot"; tone: theme.info; size: 18; anchors.verticalCenter: parent.verticalCenter }
            Text {
                width: parent.parent.width - 18 - theme.s2
                text: e.title
                color: theme.text
                font.family: theme.display; font.pixelSize: theme.sizeH2; font.weight: Font.DemiBold
                wrapMode: Text.Wrap
                anchors.verticalCenter: parent.verticalCenter
            }
        }
        Text { width: parent.width; text: e.sentence; color: theme.text; font.pixelSize: theme.sizeBody; lineHeight: 1.35; wrapMode: Text.Wrap }
        Rectangle {   // the technical text, second: selectable so it can be pasted into a report
            visible: e.detail !== ""
            width: parent.width
            height: tech.height + 2 * theme.s2
            radius: theme.radius
            color: theme.raised
            TextEdit {
                id: tech
                x: theme.s3; y: theme.s2
                width: parent.width - 2 * theme.s3
                text: e.detail
                readOnly: true
                selectByMouse: true
                textFormat: TextEdit.PlainText
                wrapMode: TextEdit.Wrap
                color: theme.textMuted
                font.family: theme.mono; font.pixelSize: theme.sizeData
                selectionColor: theme.gold; selectedTextColor: theme.goldInk
                Accessible.name: "Technical detail"
            }
        }
        Flow {
            visible: e.canAct
            width: parent.width
            spacing: theme.s3
            Action { theme: e.theme; primary: e.kind !== "no-url"; text: "Retry"; onTriggered: e.retried() }
            Action { theme: e.theme; primary: e.kind === "no-url"; text: "Open Settings"; onTriggered: e.openSettings() }
        }
    }
}
