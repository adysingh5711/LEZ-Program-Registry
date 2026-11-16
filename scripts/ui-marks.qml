// Renders the program mark (components/ProgramMark.qml): 24 sample program IDs at 20, 40 and 72 px, and one ID at eight sizes
// from 12 to 56 px, in colour on the panel. The distinctness and stability checks are in scripts/ui-store-check.qml.
//   qml scripts/ui-marks.qml -- <out dir>      (scripts/ui-shots.sh runs it; writes program-marks.png)
import QtQuick
import "../modules/lez_registry_ui/qml"
import "../modules/lez_registry_ui/qml/components"

Item {
    id: win
    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property string b58: "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    // 24 ids of 44 base58 characters from a fixed generator: the same sheet on every run
    readonly property var ids: {
        var out = [], x = 12345
        for (var i = 0; i < 24; i++) {
            var s = ""
            for (var k = 0; k < 44; k++) { x = (Math.imul(x, 1103515245) + 12345) >>> 0; s += b58[(x >>> 16) % 58] }
            out.push(s)
        }
        return out
    }
    readonly property var sizes: [12, 16, 20, 24, 32, 40, 48, 56]
    width: 6 * 156 + 5 * 16 + 32; height: 4 * 72 + 3 * 24 + 24 + 56 + 32
    Theme { id: th }
    Rectangle {
        id: sheet
        anchors.fill: parent
        color: th.page
        Grid {
            x: 16; y: 16
            columns: 6; rowSpacing: 24; columnSpacing: 16
            Repeater {
                model: win.ids
                Row {
                    id: cellRow
                    required property string modelData
                    spacing: th.s3
                    Repeater {
                        model: [20, 40, 72]
                        Item {
                            id: slot
                            required property int modelData
                            width: modelData; height: 72
                            ProgramMark { anchors.bottom: parent.bottom; theme: th; program: cellRow.modelData; size: slot.modelData; decorative: true }
                        }
                    }
                }
            }
        }
        Row {
            x: 16; y: parent.height - 56 - 16
            spacing: th.s4
            Repeater {
                model: win.sizes
                Item {
                    id: sz
                    required property int modelData
                    width: modelData; height: 56
                    ProgramMark { anchors.bottom: parent.bottom; theme: th; program: win.ids[0]; size: sz.modelData; decorative: true }
                }
            }
        }
    }
    Timer {
        interval: 800; running: true
        onTriggered: sheet.grabToImage(function (r) { r.saveToFile(win.args[0] + "/program-marks.png"); Qt.quit() })
    }
}
