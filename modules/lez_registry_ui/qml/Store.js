// Store model helpers (ADR-30): pure functions, no UI, no module call. They turn the entry rows of listEntries and
// searchEntries into program groups and shelves. Every rule is a fact about the rows that a reader can recompute:
// no popularity, no rating, no score. Every order ends in the program ID, so equal input gives equal output.
// A row is the entry fields plus `no_program` and, from a core that has them, `verdict`.
.pragma library
.import "KnownTags.js" as Tags

function str(v) { return v === undefined || v === null ? "" : String(v) }
// "2025-10-09 08:53 UTC" for a time in ms; "" for none
function stamp(ms) { return ms ? new Date(ms).toISOString().slice(0, 16).replace("T", " ") + " UTC" : "" }
function num(v) { return typeof v === "number" && isFinite(v) ? v : 0 }
// "7Xb9...1ZkA": the short program ID of a card
function shortId(p) { p = str(p); return p.length > 12 ? p.slice(0, 4) + "..." + p.slice(-4) : p }

// Same names as Theme.verdictNames (ADR-26); a test keeps the two lists equal.
var verdictNames = ["match", "mismatch", "stale", "build-failed", "source-unavailable", "unverified"]
// undefined when the row carries no verdict (an older core). An unknown name is "unverified", never "match".
function verdictOf(row) {
    var v = row ? row.verdict : undefined
    if (v === undefined || v === null) return undefined
    return verdictNames.indexOf(v) >= 0 ? v : "unverified"
}
// The word of a verdict on a card or a row (ADR-26). A cache answer is a record, not a read: the word says "on file" (an
// unverified row has nothing on file, so that stays). "" when there is no verdict (an older core).
var verdictWords = { "match": "Verified match", "mismatch": "Does not match", "stale": "Stale", "build-failed": "Build failed",
    "source-unavailable": "Source unavailable", "unverified": "Not verified" }
var verdictWordsOnFile = { "match": "Match on file", "mismatch": "Mismatch on file", "stale": "Stale on file", "build-failed": "Build failed on file",
    "source-unavailable": "Unavailable on file", "unverified": "Not verified" }
function verdictWord(v, fromCache) { return !v ? "" : (fromCache ? verdictWordsOnFile : verdictWords)[v] || "" }

// The first line of a description that has text, trimmed: the one-liner of a card. Plain text only (the caller draws PlainText).
function oneLiner(d) {
    var ls = str(d).split(/\r?\n/)
    for (var i = 0; i < ls.length; i++) { var t = ls[i].trim(); if (t !== "") return t }
    return ""
}

function hasVerdict(rows) { return rows.some(function (r) { return verdictOf(r) !== undefined }) }

function cmp(a, b) { return a < b ? -1 : a > b ? 1 : 0 }   // not localeCompare: its order depends on the machine
// newest registration first, then the claim's author, so two claims with one seq still have one order
function newerRow(a, b) { return num(b.seq) - num(a.seq) || cmp(str(a.author), str(b.author)) }

// Group rows by program. The face is the deployer row (the newest if the core sent two), else the newest third-party row
// (`claimOnly`). Every other row of the program is an "other description" with its own verdict. Groups sort by face, newest first.
function group(rows) {
    var by = {}, order = []
    ;(rows || []).forEach(function (r) {
        var p = str(r.program)
        if (!by[p]) { by[p] = []; order.push(p) }
        by[p].push(r)
    })
    var groups = order.map(function (p) {
        var rs = by[p].slice().sort(function (a, b) { return ((a.kind === "deployer" ? 0 : 1) - (b.kind === "deployer" ? 0 : 1)) || newerRow(a, b) })
        var face = rs[0]
        return { program: p, face: face, others: rs.slice(1), size: rs.length, claimOnly: face.kind !== "deployer",
            noProgram: face.no_program === true, verdict: verdictOf(face), name: str(face.name), seq: num(face.seq) }
    })
    return sortGroups(groups, "newest")
}

// "newest": highest seq of the face. "name": A to Z, ignoring case. "updated": face updated_at_ms. Ties: name, then program ID.
function sortGroups(groups, mode) {
    var key = { newest: function (a, b) { return b.seq - a.seq },
        name: function () { return 0 },
        updated: function (a, b) { return num(b.face.updated_at_ms) - num(a.face.updated_at_ms) } }[mode] || function () { return 0 }
    return groups.slice().sort(function (a, b) {
        return key(a, b) || cmp(a.name.toLowerCase(), b.name.toLowerCase()) || cmp(a.name, b.name) || cmp(a.program, b.program)
    })
}

// A shelf that is not ordered by date: newest first, but a program with no code on chain goes last.
function stable(groups) {
    var base = sortGroups(groups, "newest")
    return base.filter(function (g) { return !g.noProgram }).concat(base.filter(function (g) { return g.noProgram }))
}

// The shelves, in their fixed order, each with the rule that decides it. `verified` appears only when rows carry a
// verdict (an older core has none), and then even when empty, so the page can say how to fill it.
// A shelf is hidden (left out) when empty, except `verified`. Membership is a fact about the face of the group.
// `fromCache`: the verdicts are as of the local index (ADR-28), so the verified shelf says "on file", never "verified".
function shelves(groups, fromCache) {
    var carries = groups.some(function (g) { return g.verdict !== undefined })
    var all = [
        { id: "recent", title: "Recently registered", rule: "Newest first", dated: true,
            pick: function () { return true } },
        { id: "verified", title: fromCache ? "Matched on file" : "Verified on this machine",
            rule: fromCache ? "A rebuild on this machine matched, as of the local index. Not checked live" : "A rebuild on this machine matched", needsVerdict: true,
            pick: function (g) { return g.verdict === "match" } },
        { id: "idl", title: "With an interface", rule: "The entry names an IDL",
            pick: function (g) { return str(g.face.idl_cid) !== "" } },
        { id: "source", title: "Source archived on Logos Storage", rule: "The source archive is on Logos Storage",
            pick: function (g) { return str(g.face.source_cid) !== "" } }
    ]
    var out = []
    all.forEach(function (s) {
        if (s.needsVerdict && !carries) return
        var gs = groups.filter(s.pick)
        gs = s.dated ? sortGroups(gs, "newest") : stable(gs)
        if (gs.length === 0 && !s.needsVerdict) return
        out.push({ id: s.id, title: s.title, rule: s.rule, dated: s.dated === true, groups: gs, count: gs.length })
    })
    return out
}

// The tag tiles: one per known tag that a face carries, in tile order, then "Other" for faces with none. A face with
// two known tags is in two tiles. Tiles with no program are left out. The rule line is the tile's own: "Tagged token by their authors".
function tagTiles(groups) {
    var by = {}
    groups.forEach(function (g) {
        var ks = Tags.known(g.face.tags)
        if (ks.length === 0) ks = ["other"]
        ks.forEach(function (k) { (by[k] = by[k] || []).push(g) })
    })
    return Tags.tiles.concat([Tags.other]).filter(function (t) { return by[t.tag] }).map(function (t) {
        return { tag: t.tag, title: t.title, rule: t.tag === "other" ? "No known tag" : "Tagged " + t.tag + " by their authors", groups: stable(by[t.tag]), count: by[t.tag].length }
    })
}

// Facts counted from the loaded rows: programs, authors, programs whose face names an IDL (the "With an interface" shelf), programs
// whose face names a source archive, how many programs a rebuild here matched (null when no row
// carries a verdict), and the newest registration time in ms (0 when empty).
function ledger(rows) {
    var gs = group(rows), authors = {}
    ;(rows || []).forEach(function (r) { authors[str(r.author)] = true })
    return { programs: gs.length, entries: (rows || []).length, authors: Object.keys(authors).length,
        withIdl: gs.filter(function (g) { return str(g.face.idl_cid) !== "" }).length,
        archived: gs.filter(function (g) { return str(g.face.source_cid) !== "" }).length,
        verified: hasVerdict(rows || []) ? gs.filter(function (g) { return g.verdict === "match" }).length : null,
        newestMs: (rows || []).reduce(function (m, r) { return Math.max(m, num(r.registered_at_ms)) }, 0) }
}

// Which entry of the registry a row is: the deployer's (one for each program) or one author's claim.
function rowKey(r) { return str(r.kind) + "|" + str(r.program) + "|" + (r.kind === "deployer" ? "" : str(r.author)) }

// The cards of a search or a filter. `rows` are the rows that matched, `all` the whole registry as last listed. A program is drawn with its face in
// the whole registry (its deployer entry), not with whatever row matched: a search for a claim's words must not turn the card into "Claim by ...".
// `matchOther` is true when the face itself is not among the rows that matched: the card then says so in one line. A program that `all`
// does not hold (the list was not read yet) keeps the group of the matched rows, with `unread`: whether it has a deployer entry is not known.
function withFaces(rows, all) {
    var hit = {}, full = {}
    ;(rows || []).forEach(function (r) { hit[rowKey(r)] = true })
    group(all || []).forEach(function (g) { full[g.program] = g })
    return group(rows).map(function (g) {
        var f = full[g.program]
        if (!f) { g.unread = true; return g }
        var o = {}
        for (var k in f) o[k] = f[k]
        o.matchOther = hit[rowKey(f.face)] !== true
        return o
    })
}

// The rows of the table in the order asked for. Deployer entries stay first (a claim is not a program's own entry). "newest": highest seq, then
// name. "name": A to Z ignoring case, then newest. Ties end in the program ID and the author, so equal input gives equal output.
function sortRows(rows, mode) {
    var byName = function (a, b) { return cmp(str(a.name).toLowerCase(), str(b.name).toLowerCase()) || cmp(str(a.name), str(b.name)) }
    var key = mode === "name" ? function (a, b) { return byName(a, b) || num(b.seq) - num(a.seq) } : function (a, b) { return num(b.seq) - num(a.seq) || byName(a, b) }
    return (rows || []).slice().sort(function (a, b) {
        return ((a.kind === "deployer" ? 0 : 1) - (b.kind === "deployer" ? 0 : 1)) || key(a, b) || cmp(str(a.program), str(b.program)) || cmp(str(a.author), str(b.author))
    })
}
