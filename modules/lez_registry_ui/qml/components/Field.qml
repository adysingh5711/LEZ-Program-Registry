// One row of the definition list: a muted label and a selectable value (data face for IDs and hashes).
// Wide: label column, then the value. Below compactWidth the label stacks above the value (the value gets the full
// width). A long token (hash, ID) breaks into equal lines (Theme.fitToken); text with spaces wraps at words, and
// the "(revision N)" part is written with no-break spaces by the page, so it never splits.
// `copyable` adds a CopyIconButton that copies the value as one line (the selection copies what is shown, line breaks included).
import QtQuick

Item {
    id: f
    required property QtObject theme
    property string label
    property string value
    property bool mono: false
    property bool copyable: false
    readonly property bool stacked: width < theme.compactWidth
    readonly property real valueX: stacked ? 0 : 168 + theme.s4
    readonly property real valueW: Math.max(40, width - valueX - (copyable && !stacked ? btn.width + theme.s2 : 0))
    readonly property bool token: mono && !/\s/.test(value)
    readonly property real headH: copyable ? btn.height : lab.implicitHeight   // stacked: the label row
    implicitHeight: stacked ? val.y + val.implicitHeight + theme.s2
                            : Math.max(val.y + val.implicitHeight + theme.s2, copyable ? btn.height + theme.s2 : 0)
    width: parent ? parent.width : 0
    visible: value !== ""

    Text {
        id: lab
        x: 0
        y: f.stacked ? theme.s1 + (f.headH - implicitHeight) / 2 : theme.s2
        width: f.stacked ? f.width - (f.copyable ? btn.width + theme.s2 : 0) : 168
        text: f.label
        color: theme.textMuted
        font.pixelSize: theme.sizeBody
        wrapMode: Text.Wrap
    }
    CopyIconButton {
        id: btn
        visible: f.copyable
        theme: f.theme
        payload: f.value
        what: f.label
        x: f.width - width
        y: f.stacked ? theme.s1 : 1
    }
    TextEdit {
        id: val
        x: f.valueX
        y: f.stacked ? theme.s1 + f.headH + (f.copyable ? 0 : theme.s1) : theme.s2
        width: f.valueW
        text: f.token ? f.theme.fitToken(f.value, f.valueW) : f.value
        readOnly: true
        textFormat: TextEdit.PlainText   // chain data is untrusted: never rich text (it could fetch images)
        selectByMouse: true
        wrapMode: f.token ? TextEdit.WrapAnywhere : TextEdit.Wrap
        color: theme.text
        font.family: f.mono ? theme.mono : Qt.application.font.family
        font.pixelSize: f.mono ? theme.sizeData : theme.sizeBody
        selectionColor: theme.gold
        selectedTextColor: theme.goldInk
        Accessible.name: f.label + " " + f.value
    }
    Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: theme.edge }
}
