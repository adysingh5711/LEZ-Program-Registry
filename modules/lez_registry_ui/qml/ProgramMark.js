// The program mark, as data (ADR-30). The program ID alone decides the figure, so the same program draws the same mark
// on every machine and no author can pick it. Pure functions, so a test can check them without drawing anything.
//
// The figure is a 5 x 5 grid mirrored about the vertical axis: 14 free cells (columns 0 to 2, minus the centre) and a centre
// that is always a lozenge, so no mark is blank. Each free cell takes 2 bits of the hash: 0 empty, 1 outline lozenge, 2 solid
// lozenge, 3 chevron. A change to this file changes every mark: ProgramMark's vectors in scripts/ui-store-check.qml pin it.
.pragma library

var N = 5
var EMPTY = 0, OUTLINE = 1, SOLID = 2, CHEVRON = 3

// FNV-1a over the UTF-16 units of the ID, then the murmur3 finaliser. `seed` gives independent words from one ID.
function word(id, seed) {
    var h = (0x811c9dc5 + Math.imul(seed + 1, 0x9e3779b9)) >>> 0
    for (var i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 0x01000193) >>> 0
    h ^= h >>> 16; h = Math.imul(h, 0x85ebca6b) >>> 0
    h ^= h >>> 13; h = Math.imul(h, 0xc2b2ae35) >>> 0
    return (h ^ (h >>> 16)) >>> 0
}

// 25 cell states, row by row (index = row * 5 + column)
function grid(id) {
    id = id === undefined || id === null ? "" : String(id)
    var w = [word(id, 0), word(id, 1)], g = [], n = 0
    for (var r = 0; r < N; r++) {
        var half = []
        for (var c = 0; c <= 2; c++) {
            if (r === 2 && c === 2) { half.push(SOLID); continue }   // the centre
            half.push((w[n >> 4] >>> ((n & 15) * 2)) & 3)
            n++
        }
        g.push(half[0], half[1], half[2], half[1], half[0])
    }
    return g
}

// the grid as 25 digits: equal ID, equal key. Different keys mean different marks.
function key(id) { return grid(id).join("") }
