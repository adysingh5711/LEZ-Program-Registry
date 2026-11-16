// The program mark (ADR-30): a small symmetric figure of lozenges and chevrons, drawn from the program ID alone
// (ProgramMark.js). Gold tones only: colour carries status in this UI, never identity. It is an identity mark, not a
// trust mark: no verdict colour, no seal. It is the fallback icon of a card and the small mark beside a program ID.
// Never in a Table row and never behind text (DESIGN.md, pattern rule 1 and 3). Drawn with QtQuick.Canvas, no raster.
// Under 24 px every filled cell is a solid lozenge (full gold for solid, dim gold for the others); from 24 px up the
// outline and chevron cells draw as themselves.
import QtQuick
import "../ProgramMark.js" as PM

Rectangle {
    id: pm
    required property QtObject theme
    property string program: ""
    property int size: 20
    property string label: "Program mark, drawn from the program ID"
    property bool decorative: false          // the caller already names the program: screen readers skip the mark
    readonly property var cells: PM.grid(program)
    readonly property bool small: size < 24
    width: size; height: size
    color: theme.panel
    radius: theme.radius
    border.width: theme.hairline
    border.color: theme.edge
    Accessible.role: Accessible.Graphic
    Accessible.name: label
    Accessible.ignored: decorative

    Canvas {
        id: cv
        anchors.fill: parent
        onPaint: {
            var c = getContext("2d"), n = PM.N, pad = pm.size < 24 ? 2 : Math.round(pm.size * 0.1) + 1
            var cell = (pm.size - 2 * pad) / n, lw = Math.max(1, pm.size / 40)
            c.reset()
            c.lineJoin = "miter"
            c.lineWidth = lw
            for (var r = 0; r < n; r++) for (var q = 0; q < n; q++) {
                var s = pm.cells[r * n + q]
                if (s === PM.EMPTY) continue
                var cx = pad + (q + 0.5) * cell, cy = pad + (r + 0.5) * cell, h = cell * 0.5
                var centre = r === 2 && q === 2
                var tone = centre ? pm.theme.goldBright : s === PM.SOLID ? pm.theme.gold : pm.theme.goldDim
                c.strokeStyle = tone; c.fillStyle = tone
                c.beginPath()
                if (s === PM.CHEVRON && !pm.small) {     // a chevron points up; the mirror of it is itself
                    c.moveTo(cx - h * 0.8, cy + h * 0.35); c.lineTo(cx, cy - h * 0.55); c.lineTo(cx + h * 0.8, cy + h * 0.35)
                    c.lineWidth = Math.max(1, cell * 0.14)
                    c.stroke()
                    continue
                }
                var k = h * (pm.small ? 0.85 : 0.9)   // small: the lozenge is 0.85 of the cell, so neighbours do not touch at the tips
                c.moveTo(cx, cy - k); c.lineTo(cx + k, cy); c.lineTo(cx, cy + k); c.lineTo(cx - k, cy); c.closePath()
                if (s === PM.OUTLINE && !pm.small) { c.lineWidth = lw; c.stroke() } else c.fill()
            }
        }
    }
    onProgramChanged: cv.requestPaint()
    onSizeChanged: cv.requestPaint()
}
