// Renders the six trust seals at 14, 24 and 56 px, in colour and in greyscale, so that each can be told apart without colour.
//   qml scripts/ui-seals.qml -- <out dir> <docs dir>      (scripts/ui-shots.sh runs it)
import QtQuick
import "../modules/lez_registry_ui/qml"
import "../modules/lez_registry_ui/qml/components"

Item {
    id: win
    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property var rows: [
        ["match", "Verified match"], ["mismatch", "Does not match"], ["stale", "Stale"],
        ["build-failed", "Build failed"], ["source-unavailable", "Source unavailable"], ["unverified", "Not verified on this machine"]
    ]
    width: 1120
    height: 24 + rows.length * 80
    Theme { id: th }
    Rectangle {
        id: sheet
        width: 560; height: parent.height
        color: th.panel
        Column {
            x: th.s5; y: th.s5
            spacing: th.s5 - 4
            Repeater {
                model: win.rows
                Row {
                    id: r
                    required property var modelData
                    spacing: th.s5
                    height: 56
                    Text { width: 200; anchors.verticalCenter: parent.verticalCenter; text: r.modelData[1]; color: th.text; font.pixelSize: th.sizeBody }
                    Repeater {
                        model: [th.sealSm, th.sealMd, th.sealLg]
                        Item {
                            id: cell
                            required property int modelData
                            width: 64; height: 56
                            TrustSeal { anchors.centerIn: parent; theme: th; verdict: r.modelData[0]; label: r.modelData[1]; size: cell.modelData }
                        }
                    }
                }
            }
        }
    }
    Canvas {   // the same sheet, each pixel replaced by its luminance
        id: grey
        x: sheet.width   // beside the sheet: the window is twice as wide, the canvas must really be on screen to be rendered
        width: 560; height: win.height
        property url src
        onImageLoaded: requestPaint()
        onPaint: {
            if (src == "") return
            var c = getContext("2d")
            c.drawImage(src, 0, 0)
            var d = c.getImageData(0, 0, width, height), o = c.createImageData(width, height), dd = d.data, od = o.data   // keep the arrays: each `.data` read is a copy
            for (var i = 0; i < dd.length; i += 4) {
                var g = 0.2126 * dd[i] + 0.7152 * dd[i + 1] + 0.0722 * dd[i + 2]
                od[i] = od[i + 1] = od[i + 2] = g
                od[i + 3] = 255
            }
            c.clearRect(0, 0, width, height)
            c.drawImage(o, 0, 0)
            ready = true
        }
        property bool done: false
        property bool ready: false   // set by the paint that holds the grey pixels; an earlier empty paint must not be grabbed
        onPainted: if (ready && !done) {
            done = true
            grabToImage(function (r) { r.saveToFile(args[0] + "/trust-seals-grey.png"); r.saveToFile(args[1] + "/trust-seals-grey.png"); Qt.quit() })
        }
    }
    Timer {
        interval: 800; running: true
        onTriggered: sheet.grabToImage(function (r) {
            r.saveToFile(args[0] + "/trust-seals.png")
            r.saveToFile(args[1] + "/trust-seals.png")
            grey.src = "file://" + args[0] + "/trust-seals.png"
            grey.loadImage(grey.src)
        })
    }
}
