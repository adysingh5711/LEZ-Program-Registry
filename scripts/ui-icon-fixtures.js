// Test icons for the mock core and the icon tests: generated pixels, so no binary file is committed. `pixel` is the one source of
// truth (a test compares the drawn pixel with it); bytes values run over 0 and past 127, so a base64 bug in the UI cannot hide.
.pragma library

// "gradient": red grows to the right, green downward, a 4 px transparent corner at the top left. "checker": 8 px gold and ink squares.
function pixel(kind, w, x, y) {
    if (kind === "checker") return ((x >> 3) + (y >> 3)) & 1 ? [203, 168, 96, 255] : [26, 28, 44, 255]
    var a = x < 4 && y < 4 ? 0 : 255
    return [Math.round(x * 255 / (w - 1)), Math.round(y * 255 / (w - 1)), 200, a]
}
function bytes(kind, w) {
    var out = new Uint8Array(w * w * 4), o = 0
    for (var y = 0; y < w; y++) for (var x = 0; x < w; x++) { var p = pixel(kind, w, x, y); out[o++] = p[0]; out[o++] = p[1]; out[o++] = p[2]; out[o++] = p[3] }
    return out
}
var A = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
function b64encode(b) {
    var s = ""
    for (var i = 0; i < b.length; i += 3) {
        var n = (b[i] << 16) | ((i + 1 < b.length ? b[i + 1] : 0) << 8) | (i + 2 < b.length ? b[i + 2] : 0)
        s += A[(n >> 18) & 63] + A[(n >> 12) & 63] + (i + 1 < b.length ? A[(n >> 6) & 63] : "=") + (i + 2 < b.length ? A[n & 63] : "=")
    }
    return s
}
// the `icon` object of a getListing reply
function icon(kind, w) { return { w: w, h: w, rgba: b64encode(bytes(kind, w)) } }
