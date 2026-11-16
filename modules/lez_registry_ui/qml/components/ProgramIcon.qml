// The icon box of a program (ADR-29, ADR-30): the author's icon when there is a valid one, else the generated ProgramMark.
// The tile is the same in all six verdicts: no seal, ring, tint or badge ever goes on it. An author icon never changes a trust
// state and never stands alone.
//
// CALL-SITE RULE: never place this without the author label or the kind word beside it in the same block (a name and a logo are
// not unique, and anyone can write a third-party entry). A card draws it only for a deployer entry (`icon` is null otherwise, and
// the fallback is the mark); a third-party entry's own icon belongs to that claim's own row, at 40 px, with "Claim by ..." beside it.
//
// `icon` is { w, h, data: Uint8Array of w*h*4 straight-alpha RGBA } from IconLoader.peek(cid).icon, or null. The host blocks every
// image URL, so the pixels are drawn on a Canvas: ctx.drawImage(imageData, 0, 0) (putImageData draws nothing in Basecamp) and the
// item is scaled, so a 64 px icon fits a 48 px tile.
import QtQuick

Item {
    id: pi
    required property QtObject theme
    property string program: ""
    property int size: 48
    property var icon: null
    property bool decorative: false      // the caller already names the program: screen readers skip the icon
    readonly property bool authorIcon: icon !== null && icon !== undefined && icon.data !== undefined && icon.w > 0
    property int paints: 0               // counts finished paints (tests wait on it)
    readonly property alias canvas: cv
    width: size; height: size

    ProgramMark { visible: !pi.authorIcon; theme: pi.theme; program: pi.program; size: pi.size; decorative: pi.decorative }

    Rectangle {
        visible: pi.authorIcon
        anchors.fill: parent
        color: pi.theme.panel
        radius: pi.theme.radius
        border.width: pi.theme.hairline
        border.color: pi.theme.edge
        Accessible.role: Accessible.Graphic
        Accessible.name: "Icon supplied by the author of this entry"
        Accessible.ignored: pi.decorative
        Item {
            x: 1; y: 1; width: pi.size - 2; height: pi.size - 2
            clip: true
            Canvas {
                id: cv
                objectName: "iconCanvas"
                width: pi.authorIcon ? pi.icon.w : 1
                height: pi.authorIcon ? pi.icon.h : 1
                scale: pi.authorIcon ? (pi.size - 2) / pi.icon.w : 1
                transformOrigin: Item.TopLeft
                onPaint: {
                    if (!pi.authorIcon) return
                    var c = getContext("2d"), w = pi.icon.w, h = pi.icon.h, src = pi.icon.data
                    var img = c.createImageData(w, h), px = img.data, n = w * h * 4
                    for (var i = 0; i < n; i++) px[i] = src[i]
                    c.clearRect(0, 0, w, h)
                    c.drawImage(img, 0, 0)
                }
                onPainted: pi.paints++
            }
        }
    }
    onIconChanged: cv.requestPaint()
}
