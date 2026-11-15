// A command in the data face with a copy button. Confirms in `ok` text for 2 s, no modal (DESIGN.md screen 5).
// Wide: the text, the button on its right. Below compactWidth ("stacked"): the text takes the full width and the button
// sits under it, full width. The shown text breaks before each flag and puts a long ID on its own, evenly split lines
// (Theme.fitToken), so no token is cut mid-word; the button copies `command`, one line.
import QtQuick

Rectangle {
    id: c
    required property QtObject theme
    property string command
    property bool copied: false
    property bool primary: true          // one gold action per screen: a second block on a screen sets this false
    readonly property bool stacked: width < theme.compactWidth
    readonly property real textW: stacked ? width - 2 * theme.s4 : width - btn.implicitWidth - theme.s4 - theme.s3 - theme.s2
    // Lines: the command, a flag per line; a token too long for the width starts its own lines.
    readonly property string shown: {
        var out = []
        c.command.replace(/ (--[a-z])/g, "\n  $1").split("\n").forEach(function (line) {
            var ind = line.match(/^ */)[0], cur = ""
            line.trim().split(" ").forEach(function (w) {
                if (w.length * c.theme.monoChar > c.textW) { if (cur !== "") out.push(ind + cur); out.push(c.theme.fitToken(w, c.textW)); cur = "" }
                else cur = cur === "" ? w : cur + " " + w
            })
            if (cur !== "") out.push(ind + cur)
        })
        return out.join("\n")
    }
    implicitHeight: stacked ? cmd.height + btn.implicitHeight + 2 * theme.s3 + theme.s2
                            : Math.max(theme.controlHeight + 2 * theme.s2, cmd.implicitHeight + 2 * theme.s3)
    radius: theme.radius
    color: theme.raised

    TextEdit {
        id: copyBuf
        visible: false
        text: c.command
    }
    TextEdit {
        id: cmd
        x: theme.s4
        y: c.stacked ? theme.s3 : (c.height - height) / 2
        width: c.textW
        text: c.shown
        readOnly: true
        textFormat: TextEdit.PlainText   // chain data is untrusted: never rich text (it could fetch images)
        selectByMouse: true
        wrapMode: TextEdit.Wrap
        color: theme.text
        font.family: theme.mono
        font.pixelSize: theme.sizeData
        selectionColor: theme.gold
        selectedTextColor: theme.goldInk
        Accessible.name: "Command " + c.command
    }
    Action {
        id: btn
        theme: c.theme
        x: c.stacked ? theme.s2 : c.width - width - theme.s2
        y: c.stacked ? cmd.y + cmd.height + theme.s3 : (c.height - height) / 2
        width: c.stacked ? c.width - 2 * theme.s2 : implicitWidth
        text: c.copied ? "Copied" : "Copy command"
        primary: c.primary && !c.copied
        onTriggered: {
            copyBuf.selectAll(); copyBuf.copy(); copyBuf.deselect()
            c.copied = true
            timer.restart()
        }
    }
    Timer { id: timer; interval: 2000; onTriggered: c.copied = false }
}
