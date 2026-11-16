// QtTest of the store helpers (qml/Store.js, qml/KnownTags.js): grouping, faces, shelves, tags, ordering. No UI.
//   scripts/ui-shots.sh runs it with qmltestrunner.
import QtQuick
import QtTest
import "../modules/lez_registry_ui/qml"
import "../modules/lez_registry_ui/qml/Store.js" as Store
import "../modules/lez_registry_ui/qml/KnownTags.js" as Tags
import "../modules/lez_registry_ui/qml/ProgramMark.js" as PM

TestCase {
    name: "store"
    Theme { id: th }
    function row(program, kind, seq, o) {
        var r = { kind: kind, program: program, author: "a" + seq, name: "n-" + program, version: "1", author_label: "A", tags: [], idl_cid: "", source_cid: null,
            no_program: false, registered_at_ms: 1000 * seq, updated_at_ms: 1000 * seq, seq: seq }
        for (var k in o) r[k] = o[k]
        return r
    }
    function ids(gs) { return gs.map(function (g) { return g.program }).join(",") }
    function shelf(ss, id) { return ss.filter(function (s) { return s.id === id })[0] }

    function test_verdict_names_match_theme() { compare(Store.verdictNames, th.verdictNames) }

    function test_verdict_words_and_one_liner() {
        th.verdictNames.forEach(function (v) { verify(Store.verdictWord(v, false) !== ""); verify(Store.verdictWord(v, true) !== "") })
        compare(Store.verdictWord("match", false), "Verified match"); compare(Store.verdictWord("match", true), "Match on file")
        compare(Store.verdictWord("unverified", true), "Not verified")            // nothing on file for it: the word stays
        compare(Store.verdictWord(undefined, false), ""); compare(Store.verdictWord("quantum", false), "")   // no verdict, no word
        compare(Store.oneLiner("\n  \r\nFirst line.  \nSecond."), "First line."); compare(Store.oneLiner(undefined), ""); compare(Store.oneLiner(" \n "), "")
    }

    function test_group_with_and_without_third_party() {
        var gs = Store.group([row("p", "third-party", 9, { verdict: "stale" }), row("p", "deployer", 2, { verdict: "match" }), row("q", "deployer", 5)])
        compare(gs.length, 2)
        compare(ids(gs), "q,p")                                   // newest face first: q seq 5, p's face is the deployer, seq 2
        var p = gs[1]
        compare(p.face.kind, "deployer"); compare(p.claimOnly, false); compare(p.size, 2)
        compare(p.others.length, 1); compare(p.others[0].kind, "third-party")
        compare(Store.verdictOf(p.others[0]), "stale")             // the claim keeps its own verdict
        compare(p.verdict, "match")                                // the face's verdict, not the claim's
        compare(gs[0].others.length, 0); compare(gs[0].size, 1)
    }
    function test_third_party_only() {
        var gs = Store.group([row("t", "third-party", 3, { author: "zed" }), row("t", "third-party", 7, { author: "amy" }), row("t", "third-party", 7, { author: "bob" })])
        compare(gs.length, 1)
        compare(gs[0].claimOnly, true)
        compare(gs[0].face.author, "amy")                          // highest seq, tie: author A to Z
        compare(gs[0].others.map(function (r) { return r.author }).join(","), "bob,zed")
    }
    function test_no_verdict_key_old_core() {
        var rows = [row("a", "deployer", 1), row("b", "deployer", 2)]
        compare(Store.hasVerdict(rows), false)
        compare(Store.verdictOf(rows[0]), undefined)
        var ss = Store.shelves(Store.group(rows))
        compare(shelf(ss, "verified"), undefined)                   // no Verified shelf at all
        compare(Store.ledger(rows).verified, null)
    }
    function test_unknown_verdict_never_match() {
        compare(Store.verdictOf({ verdict: "quantum" }), "unverified")
        compare(Store.verdictOf({ verdict: "MATCH" }), "unverified")
        compare(Store.verdictOf({ verdict: "" }), "unverified")
        compare(Store.verdictOf({ verdict: null }), undefined)
        var ss = Store.shelves(Store.group([row("a", "deployer", 1, { verdict: "quantum" })]))
        compare(shelf(ss, "verified").count, 0)                     // shown (rows carry verdicts) and empty
        compare(Store.ledger([row("a", "deployer", 1, { verdict: "quantum" })]).verified, 0)
    }
    function test_tag_normalisation() {
        compare(Tags.fold(" Token "), "token"); compare(Tags.fold("ERC20"), "token"); compare(Tags.fold("fungible_token"), "token")
        compare(Tags.fold("Fungible Token"), "token"); compare(Tags.fold("DAO"), "governance"); compare(Tags.fold("tools"), "infrastructure")
        compare(Tags.fold("registry"), "infrastructure"); compare(Tags.fold("demo"), "example"); compare(Tags.fold("whatever"), ""); compare(Tags.fold(undefined), "")
        compare(Tags.known(["DeFi", "amm", "token"]), ["token", "defi"])   // tile order, each once
        compare(Tags.known("token"), []); compare(Tags.known(undefined), [])
        compare(Tags.tiles.map(function (t) { return t.tag }), ["token", "defi", "governance", "identity", "wallet", "infrastructure", "example"])
    }
    function test_tag_tiles() {
        var gs = Store.group([row("a", "deployer", 1, { tags: ["Token", "defi"] }), row("b", "deployer", 2, { tags: ["weird"] }), row("c", "deployer", 3, { tags: [] }),
            row("d", "deployer", 4, { tags: ["DEX"] }), row("d", "third-party", 9, { tags: ["token"] })])   // the claim's tags do not decide d's category
        var ts = Store.tagTiles(gs)
        compare(ts.map(function (t) { return t.tag + ":" + t.count }).join(","), "token:1,defi:2,other:2")
        compare(ids(ts[1].groups), "d,a")
        compare(ts[0].rule, "Tagged token by their authors")
        compare(Store.tagTiles([]).length, 0)
    }
    function test_shelf_membership_and_order() {
        var rows = [row("a", "deployer", 1, { verdict: "match", idl_cid: "x" }), row("b", "deployer", 4, { verdict: "unverified", idl_cid: "y", source_cid: "s" }),
            row("c", "deployer", 4, { verdict: "match", source_cid: "s" }), row("n", "deployer", 8, { verdict: "match", idl_cid: "z", no_program: true }),
            row("t", "third-party", 6, { verdict: "match", idl_cid: "w" })]
        var ss = Store.shelves(Store.group(rows))
        compare(ss.map(function (s) { return s.id }).join(","), "recent,verified,idl,source")   // the fixed order
        compare(ids(shelf(ss, "recent").groups), "n,t,b,c,a")           // seq desc, tie (b, c): name, then program id. Date order: no_program not last
        compare(ids(shelf(ss, "verified").groups), "t,c,a,n")           // newest first, the no_program card last
        compare(ids(shelf(ss, "idl").groups), "t,b,a,n")
        compare(ids(shelf(ss, "source").groups), "b,c")
        compare(shelf(ss, "idl").count, 4)
        compare(shelf(ss, "verified").rule, "A rebuild on this machine matched")
        compare(shelf(ss, "recent").rule, "Newest first")
        var sc = shelf(Store.shelves(Store.group(rows), true), "verified")   // a cache answer: "on file", never "verified"
        compare(sc.title, "Matched on file"); verify(/local index/.test(sc.rule)); compare(ids(sc.groups), "t,c,a,n")
    }
    function test_empty_shelves_are_hidden_but_verified_stays() {
        var ss = Store.shelves(Store.group([row("a", "deployer", 1, { verdict: "unverified" })]))
        compare(ss.map(function (s) { return s.id }).join(","), "recent,verified")   // idl and source: empty, hidden
        compare(shelf(ss, "verified").count, 0)
    }
    function test_sorts_are_deterministic() {
        var rows = [row("z", "deployer", 5, { name: "Beta" }), row("y", "deployer", 5, { name: "alpha" }), row("x", "deployer", 5, { name: "alpha", updated_at_ms: 99999 }), row("w", "deployer", 1, { name: "Zed" })]
        var gs = Store.group(rows)
        compare(ids(gs), "x,y,z,w")                                   // seq 5 x3: name (alpha, alpha, Beta), tie on name: program id
        compare(ids(Store.sortGroups(gs, "name")), "x,y,z,w")
        compare(ids(Store.sortGroups(gs, "updated")), "x,y,z,w")      // x was updated last, then the seq 5000 tie, then w
        compare(ids(Store.group(rows.slice().reverse())), ids(gs))     // input order changes nothing
        compare(ids(Store.sortGroups(gs, "nonsense")), "x,y,z,w")      // unknown mode: still a defined order (name, program)
    }
    // A search or a chip leaves the programs with a matching row; each card keeps its face from the whole registry.
    function test_faces_of_a_search_come_from_the_whole_registry() {
        var all = [row("p", "deployer", 2, { name: "Pool" }), row("p", "third-party", 9, { name: "Pool notes", author: "carol" }), row("q", "deployer", 5, { name: "Quay" }), row("t", "third-party", 4, { name: "Tee" })]
        // only the claim of p matched: the card is p's deployer entry, with the note; the others of p are still counted
        var gs = Store.withFaces([all[1]], all)
        compare(gs.length, 1); compare(gs[0].face.kind, "deployer"); compare(gs[0].claimOnly, false); compare(gs[0].matchOther, true); compare(gs[0].size, 2)
        // the deployer entry matched: no note
        compare(Store.withFaces([all[0], all[1]], all)[0].matchOther, false)
        // a program with a claim only keeps it as its face, no note (it is the matching row)
        var t = Store.withFaces([all[3]], all)[0]
        compare(t.claimOnly, true); compare(t.matchOther, false)
        // the registry was not read yet: the matched rows alone make the group, and nothing claims a match elsewhere
        var n = Store.withFaces([all[1]], [])[0]
        compare(n.claimOnly, true); verify(n.matchOther !== true); compare(n.unread, true)   // the card cannot say "no deployer entry"
        verify(t.unread !== true)
        compare(ids(Store.withFaces(all, all)), ids(Store.group(all)))   // everything matched: the plain groups
    }
    function test_row_sort_newest_name_and_ties() {
        var rs = [row("b", "deployer", 5, { name: "Beta" }), row("a", "deployer", 5, { name: "alpha" }), row("c", "deployer", 9, { name: "alpha" }), row("d", "third-party", 99, { name: "Aaa" }),
            row("e", "deployer", 1, { name: "Zed" })]
        compare(ids(Store.sortRows(rs, "newest")), "c,a,b,e,d")      // deployer entries first: seq desc, tie (a, b): name. The claim last
        compare(ids(Store.sortRows(rs, "name")), "c,a,b,e,d")        // name A to Z ignoring case; alpha (seq 9, then 5), Beta, Zed
        compare(ids(Store.sortRows(rs.slice().reverse(), "newest")), "c,a,b,e,d")   // input order changes nothing
        var ties = [row("m", "deployer", 3, { name: "x", author: "z" }), row("k", "deployer", 3, { name: "x", author: "y" })]
        compare(ids(Store.sortRows(ties, "newest")), "k,m"); compare(ids(Store.sortRows(ties, "name")), "k,m")   // equal seq and name: program ID
        compare(Store.sortRows(undefined, "name").length, 0)
    }
    function test_empty_registry() {
        compare(Store.group([]).length, 0); compare(Store.group(undefined).length, 0)
        compare(Store.shelves([]).length, 0); compare(Store.tagTiles([]).length, 0)
        var l = Store.ledger([]); compare(l.programs, 0); compare(l.authors, 0); compare(l.verified, null); compare(l.newestMs, 0)
    }
    function test_ledger_counts_facts() {
        var l = Store.ledger([row("a", "deployer", 1, { author: "x", verdict: "match" }), row("a", "third-party", 2, { author: "y" }), row("b", "deployer", 3, { author: "x", verdict: "stale" })])
        compare(l.programs, 2); compare(l.entries, 3); compare(l.authors, 2); compare(l.verified, 1); compare(l.newestMs, 3000)
        compare(l.withIdl, 0); compare(l.archived, 0)   // row() names no IDL and no source archive
        var l2 = Store.ledger([row("a", "deployer", 1, { idl_cid: "i", source_cid: "s" }), row("a", "third-party", 2, { idl_cid: "j" }), row("b", "third-party", 3, { idl_cid: "k" }), row("c", "deployer", 4, { source_cid: "t" })])
        compare(l2.withIdl, 2); compare(l2.archived, 2)   // counted on the face of each program: a's deployer entry and b's claim have an IDL, a's and c's have a source
        compare(l2.verified, null)                         // no row carries a verdict
    }
    function test_short_id() { compare(Store.shortId("7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA"), "7Xb9...1ZkA"); compare(Store.shortId("abc"), "abc"); compare(Store.shortId(undefined), "") }

    // ---- the program mark: the hash and the grid it draws (components/ProgramMark.qml draws exactly PM.grid) ----
    readonly property string b58: "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    function randomId(state) {   // 44 base58 characters from a seeded generator: the same ids on every run
        var s = ""
        for (var k = 0; k < 44; k++) { state.x = (Math.imul(state.x, 1664525) + 1013904223) >>> 0; s += b58[(state.x >>> 16) % 58] }
        return s
    }
    function test_mark_vectors_are_pinned() {   // a change here redraws every program's mark on every machine
        compare(PM.key("7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA"), "3020312021332330121020302")
        compare(PM.key("3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh"), "1131121312312130131030103")
        compare(PM.key(""), "0303023132332332303231213")
    }
    function test_mark_is_stable_symmetric_and_never_blank() {
        var st = { x: 7 }
        for (var i = 0; i < 50; i++) {
            var id = randomId(st), g = PM.grid(id)
            compare(g.length, 25); compare(PM.grid(id), g); compare(PM.key(id), PM.key(id))
            compare(g[12], PM.SOLID)                                   // the centre is always a lozenge
            for (var r = 0; r < 5; r++) for (var c = 0; c < 5; c++) {
                verify(g[r * 5 + c] >= 0 && g[r * 5 + c] <= 3)
                compare(g[r * 5 + c], g[r * 5 + 4 - c])                // mirror-symmetric about the vertical axis
            }
        }
        compare(PM.grid(undefined), PM.grid("")); compare(PM.grid(null).length, 25)
    }
    function test_marks_of_200_ids_are_all_different() {
        var st = { x: 99 }, seen = {}, n = 0
        for (var i = 0; i < 200; i++) { var k = PM.key(randomId(st)); verify(!seen[k], "two ids drew the same mark: " + k); seen[k] = true; n++ }
        compare(n, 200)
        verify(PM.key("a") !== PM.key("b")); verify(PM.key("a") !== PM.key("a "))   // one character changes the mark
    }
}
