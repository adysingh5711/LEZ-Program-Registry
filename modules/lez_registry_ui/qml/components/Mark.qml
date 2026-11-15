// Status mark drawn with one stroke (1.5 px up to 24 px, then growing with the size). No glyphs.
// variant: "solid" (filled diamond), "open" (outline), "half" (half filled), "dash" (open with a dash),
// "check" (with a tick), "cross" (with a cross), "solid-check" (filled, tick cut out), "bar-dot" (open, exclamation:
// build failed), "slash" (open, one diagonal: source unavailable), "dotted" (dotted outline, no fill: not verified).
// The diamond is for kind, verdict and selection only. Anything else uses a ROUND mark: "alert" (ring with a bar and a dot:
// a read or an optional part failed, nothing concluded), "ring" (open) and "disc" (filled): a plain state such as unsaved/saved.
import QtQuick

Canvas {
    id: m
    required property QtObject theme
    property string variant: "open"
    property color tone: theme.textMuted
    property int size: 12
    readonly property real stroke: Math.max(1.5, size / 24)
    implicitWidth: size
    implicitHeight: size
    width: size
    height: size
    onVariantChanged: requestPaint()
    onToneChanged: requestPaint()
    onSizeChanged: requestPaint()
    onPaint: {
        var c = getContext("2d"), h = size / 2, p = stroke / 2 + 0.5, lw = stroke, q = size * 0.28
        c.reset()
        c.strokeStyle = tone
        c.fillStyle = tone
        c.lineWidth = lw
        c.lineJoin = "miter"
        c.beginPath()
        var round = variant === "alert" || variant === "ring" || variant === "disc"
        if (round) c.arc(h, h, h - p, 0, Math.PI * 2)
        else { c.moveTo(h, p); c.lineTo(size - p, h); c.lineTo(h, size - p); c.lineTo(p, h); c.closePath() }
        if (variant === "solid" || variant === "solid-check" || variant === "disc") c.fill()
        if (variant === "dotted") c.setLineDash([lw, lw * 1.6])
        c.stroke()
        c.setLineDash([])
        if (variant === "half") {
            c.beginPath(); c.moveTo(h, p); c.lineTo(p, h); c.lineTo(h, size - p); c.closePath(); c.fill()
        }
        c.beginPath()
        c.strokeStyle = variant === "solid-check" ? theme.page : tone
        if (variant === "dash") { c.moveTo(h - q, h); c.lineTo(h + q, h) }
        if (variant === "check" || variant === "solid-check") { c.moveTo(h - q, h); c.lineTo(h - q / 4, h + q * 0.75); c.lineTo(h + q, h - q * 0.6) }
        if (variant === "cross") { c.moveTo(h - q * 0.7, h - q * 0.7); c.lineTo(h + q * 0.7, h + q * 0.7); c.moveTo(h + q * 0.7, h - q * 0.7); c.lineTo(h - q * 0.7, h + q * 0.7) }
        if (variant === "slash") { c.moveTo(h - h * 0.55, h + h * 0.55); c.lineTo(h + h * 0.55, h - h * 0.55) }
        if (variant === "bar-dot" || variant === "alert") { c.moveTo(h, h - q * 1.05); c.lineTo(h, h + q * 0.1) }
        c.stroke()
        if (variant === "bar-dot" || variant === "alert") { c.beginPath(); c.arc(h, h + q * 0.78, Math.max(0.9, lw * 0.6), 0, Math.PI * 2); c.fill() }
    }
}
