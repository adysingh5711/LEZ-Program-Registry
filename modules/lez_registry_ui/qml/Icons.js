// Author icons, as data (ADR-29). Pure functions, no UI and no module call, so a test can check them.
// The Basecamp host lets a UI module draw pixels only: file:, data: and image: sources are blocked, and Qt.atob() corrupts binary
// data (it decodes to text). So the core sends decoded RGBA pixels as base64, and this file decodes them by hand.
.pragma library

var ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
var TABLE = (function () {
    var t = []
    for (var i = 0; i < 128; i++) t.push(-1)
    for (var k = 0; k < 64; k++) t[ALPHABET.charCodeAt(k)] = k
    return t
}())

// base64 text -> Uint8Array. Padding is optional, white space is skipped, any other character gives null.
function b64decode(s) {
    s = s === undefined || s === null ? "" : String(s)
    var n = s.length
    while (n > 0 && s.charCodeAt(n - 1) === 61) n--
    var out = new Uint8Array(Math.floor(n * 3 / 4)), acc = 0, bits = 0, o = 0
    for (var i = 0; i < n; i++) {
        var c = s.charCodeAt(i), v = c < 128 ? TABLE[c] : -1
        if (v < 0) {
            if (c === 10 || c === 13 || c === 32 || c === 9) continue
            return null
        }
        acc = ((acc << 6) | v) & 0xffffff
        bits += 6
        if (bits >= 8) { bits -= 8; out[o++] = (acc >> bits) & 255 }
    }
    return out
}

// What a card or the detail page can draw: { w, h, data: Uint8Array of w*h*4 }, or null. Only a listing that is `available`
// with `icon_status` "ok" gives pixels. Any other status, an unknown word, a side that is not a whole number from 1 to 256, a
// non-square image or a byte count that is not w*h*4 gives null: the caller draws the program mark.
function decodeIcon(l) {
    if (!l || l.status !== "available" || l.icon_status !== "ok" || !l.icon) return null
    var w = l.icon.w, h = l.icon.h
    if (typeof w !== "number" || w !== Math.floor(w) || w < 1 || w > 256 || w !== h) return null
    var data = b64decode(l.icon.rgba)
    return data !== null && data.length === w * h * 4 ? { w: w, h: h, data: data } : null
}

// The two failures that mean "storage did not answer": the only ones that count against a pointer (and may be asked once more).
function isRetryable(status) { return status === "not-found" || status === "storage-unavailable" }

// The detail page's fixed sentences (docs: the failure table of the store spec). They are written here, not taken from the core's
// `reason`, so a hostile or odd reason text can never reach the screen. An unknown word gets the general sentence, never "available".
var LISTING_SENTENCES = {
    "not-found": "The listing file was not found on storage.",
    "hash-mismatch": "The listing file does not match the hash on chain. It is not shown.",
    "too-large": "The listing file is larger than this version accepts.",
    "invalid": "The listing file is not in a format this version reads.",
    "storage-unavailable": "The listing file is not available from storage now."
}
var ICON_SENTENCES = {
    "not-found": "The icon is not shown: it was not found on storage.",
    "hash-mismatch": "The icon is not shown: it does not match its hash.",
    "too-large": "The icon is not shown: it is larger than this version accepts.",
    "invalid": "The icon is not shown: it is not a picture this version reads."
}
function listingSentence(status) { return LISTING_SENTENCES[status] || "The listing is not shown: this version cannot read it." }
// "" when there is nothing to say (the icon is fine, or the author gave none)
function iconSentence(iconStatus) {
    if (iconStatus === "ok" || iconStatus === "none" || iconStatus === "" || iconStatus === undefined || iconStatus === null) return ""
    return ICON_SENTENCES[iconStatus] || (iconStatus === "storage-unavailable" ? "The icon is not shown: storage is not available now." : "The icon is not shown.")
}

// Listing text is the author's, so it is untrusted. It is drawn as PlainText (never markup); this also drops control characters and the
// characters that reorder text (U+202A to U+202E, U+2066 to U+2069), which the SDK refuses at publish time but a hand-made file may carry.
// New lines stay; a carriage return and the Unicode line and paragraph separators become one. The invisible direction marks
// (U+200E, U+200F, U+061C) go too: they draw nothing and only move the text around them.
function plain(s) {
    s = s === undefined || s === null ? "" : String(s)
    return s.replace(/\r\n?|[\u2028\u2029]/g, "\n").replace(/[\u0000-\u0009\u000B-\u001F\u007F-\u009F\u200E\u200F\u061C\u202A-\u202E\u2066-\u2069]/g, "")
}
