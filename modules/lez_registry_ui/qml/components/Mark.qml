// Status mark drawn with one 1.5 px stroke (DESIGN.md "Trust label rendering"). No glyphs.
// variant: "solid" (filled diamond), "open" (outline), "half" (half filled), "dash" (open with a dash),
// "check" (with a tick), "cross" (with a cross).
import QtQuick

Canvas {
    id: m
    required property QtObject theme
    property string variant: "open"
    property color tone: theme.textMuted
    property int size: 12
    implicitWidth: size
    implicitHeight: size
    width: size
    height: size
    onVariantChanged: requestPaint()
    onToneChanged: requestPaint()
    onPaint: {
        var c = getContext("2d"), h = size / 2, p = 1
        c.reset()
        c.strokeStyle = tone
        c.fillStyle = tone
        c.lineWidth = 1.5
        c.beginPath()
        c.moveTo(h, p); c.lineTo(size - p, h); c.lineTo(h, size - p); c.lineTo(p, h); c.closePath()
        if (variant === "solid") c.fill()
        c.stroke()
        if (variant === "half") {
            c.beginPath(); c.moveTo(h, p); c.lineTo(p, h); c.lineTo(h, size - p); c.closePath(); c.fill()
        }
        c.beginPath()
        var q = size * 0.28
        if (variant === "dash") { c.moveTo(h - q, h); c.lineTo(h + q, h) }
        if (variant === "check") { c.moveTo(h - q, h); c.lineTo(h - q / 4, h + q * 0.75); c.lineTo(h + q, h - q * 0.6) }
        if (variant === "cross") { c.moveTo(h - q * 0.7, h - q * 0.7); c.lineTo(h + q * 0.7, h + q * 0.7); c.moveTo(h + q * 0.7, h - q * 0.7); c.lineTo(h - q * 0.7, h + q * 0.7) }
        c.stroke()
    }
}
