// Loads the UI view against a mocked core (Main.qml's `mock` hook), walks every screen and state and renders PNGs.
//   scripts/ui-shots.sh [out dir]
// Mock ids: pA is a match; "v-<verdict>" gives one of the six verdicts; "v-oldcore" and "v-oldcore-unverified" have no
// `verdict` and no `local_result` (older core); "v-quantum" has a verdict name this UI does not know; "v-match-cache" is a
// cache answer; "tp-oldcore" is an entry whose third-party view gets no answer from localMark; "hostile" is a match with markup in every chain text. List rows: the default list mixes rows with and without
// the `verdict` key and one unknown name; searching "nokey" returns rows from an older core (no key at all); the store home states
// are `homeMode` values ("noicons", "empty", "loading", "error", "cache", "oldcore": see home() below); searching "tp" returns the third-party row only; searching "cache" returns a cache answer (the other lists are live); "cacheslow", "cachefail" and "cache" then answer a Refresh with nothing, an error and a live list.
import QtQuick
import "ui-icon-fixtures.js" as Fx

Item {
    id: win
    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    width: Number(args[1])
    height: 800
    property string out: args[2]
    property string tag: args[3]
    property string docs: args[4]
    property string mode: args[5] || "full"   // full: every screen. matrix: the list and six verdicts, for the narrow widths. cards: scripts/ui-cards.qml

    property string homeMode: ""   // the state of the list with no query (the store home): "", noicons, empty, loading, error, cache, oldcore

    readonly property string pA: "7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA"
    readonly property string pB: "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh"
    function entry(kind, program, name, label) {
        return { kind: kind, program: program, author: "9QmZx3LdKe7RtVw2YpHn5BsJcUf4GaXq8TrNk6MbWvEs", name: name, version: "1.2.0",
            author_label: label, description: "Counts things on LEZ. Mock data for the layout check, long enough to wrap across the measure of the detail pane so that the line height and the column width can be judged.",
            tags: ["counter", "example"], image_id: "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12",
            idl_cid: "zDvZRwzmCounterIdlCid", idl_sha256: "00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff",
            source_url: "https://example.org/lez/counter", source_commit: "0123456789abcdef0123456789abcdef01234567", source_cid: null, source_sha256: null,
            build: { builder: "risczero/risc0-guest-builder:r0.1.88", manifest_path: "program/Cargo.toml", bin: "counter", features: "", locked: true },
            registered_at_ms: 1760000000000, updated_at_ms: 1761000000000, revision: 3, seq: 4,
            listing_cid: "", listing_sha256: "", icon_cached: false }
    }
    // Listing pointers of the list rows (getListing, docs/integrate.md "Listing and icon"): a program that has an icon, one whose
    // storage does not have the file, one hash mismatch, one with the storage node down, one whose icon fails but whose text stays,
    // one second icon. Other programs name no listing. The answers are in `listings`.
    readonly property var pointers: ({ "7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA": "cid-gradient", "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh": "cid-not-found",
        "v-quantum": "cid-hash-mismatch", "v-mismatch": "cid-down", "v-match": "cid-icon-fails", "v-stale": "cid-checker",
        "plain": "cid-text", "hostile": "cid-hostile" })
    // The detail page shows the description (line breaks kept), the links (label, host, address) and the number of screenshots. "cid-gradient" has all
    // of them; "cid-text" is text only; "cid-hostile" carries markup, a reordering character and an unbroken run: it must draw as plain text.
    function listing(cid, size) {
        var L = { status: "available", reason: null, icon: null, icon_status: "none", icon_reason: null, description: "A description from the author's listing.", links: [], screenshots: 0, cached: false }
        if (cid === "cid-gradient") {
            L.icon = Fx.icon("gradient", size); L.icon_status = "ok"; L.cached = true
            L.description = "A counter you can read and write from any program.\nIt keeps one number per account.\n\nBuilt for the LEZ examples."
            L.links = [{ label: "Documentation", url: "https://example.org/lez/counter/docs", host: "example.org" },
                { label: "Source", url: "https://git.example.org/lez/counter?ref=main&path=program/src/very/long/path/without/breaks/that/keeps/going", host: "git.example.org" }]
            L.screenshots = 2
        }
        else if (cid === "cid-text") { L.description = "Text only. No icon, no links." }
        else if (cid === "cid-hostile") {
            L.description = "<h1>Not a heading</h1> <img src='http://127.0.0.1:9/x.png'/> abc\u202Edef\u2066ghi\u2069 " + "unbroken".repeat(30) + "\nsecond line"
            L.links = [{ label: "<b>Docs</b>\u202E", url: "https://example.org/" + "a".repeat(120), host: "example.org" }]
        }
        else if (cid === "cid-checker" || cid === "cid-tp") { L.icon = Fx.icon("checker", size); L.icon_status = "ok" }
        else if (cid === "cid-icon-fails") { L.icon_status = "invalid"; L.icon_reason = "The icon is not a PNG that this version reads." }
        else if (cid === "cid-not-found") { L.status = "not-found"; L.reason = "storage has no such content"; L.description = "" }
        else if (cid === "cid-hash-mismatch") { L.status = "hash-mismatch"; L.reason = "the file does not match the hash on chain"; L.description = "" }
        else if (cid === "cid-down") { L.status = "storage-unavailable"; L.reason = "no storage node answers"; L.description = "" }
        return { listing: L }
    }
    // The six verdicts of docs/integrate.md "Local verdict": ids "v-<verdict>" (and pA, a match) map to a verdict name.
    function verdictOf(program) { return program === pA ? "match" : program.indexOf("v-") === 0 ? program.slice(2).replace(/-cache$/, "") : "unverified" }   // "v-match-cache": a match answered from the cache
    function localResult(v, program) {   // the nine keys, or null for stale and unverified
        if (v === "stale" || v === "unverified" || v === "quantum") return null
        var hex = "cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34"
        var r = { verdict: v, at_ms: 1761500000000, image_id: "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12",
            commit: "0123456789abcdef0123456789abcdef01234567", builder: "risczero/risc0-guest-builder:r0.1.88",
            rebuilt_image_id: v === "match" || v === "mismatch" ? hex : null, elf: false, reason: null, reason_text: null }
        if (v === "mismatch") { r.reason = "image-id-differs"; r.reason_text = "The rebuilt image ID differs from the one on chain." }
        if (v === "source-unavailable") { r.reason = "archive-not-found"; r.reason_text = "The storage node did not return the source archive." }
        if (program === "hostile") { r.commit = "<b>0123456789ab</b><img src='http://127.0.0.1:9/x.png'/>"; r.builder = "<i>builder</i> " + "x".repeat(80) }
        return r
    }
    // name and author label per program: one answer per ID in the list, the detail and the third-party list
    function meta(program) {
        return { "7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA": ["counter", "Alice"], "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh": ["guestbook with a long program name", "Bob Labs"],
            "v-quantum": ["hello-e2e-1794725817", "Dana"], "v-mismatch": ["ledger", "Eve"], "v-match": ["orbit", "Fay"], "v-stale": ["vault", "Gus"],
            "v-build-failed": ["relay", "Hana"], "v-source-unavailable": ["beacon", "Ivo"], "v-unverified": ["tally", "Jo"] }[program] || ["counter", "Alice"]
    }
    readonly property string hex64: "00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff"
    function tpName(program) { return program === pB ? "guestbook notes" : meta(program)[0] + " notes" }
    function mock(method, args, done) {
        if (method === "resolveProgram" && args.program === "slow") return          // never answers: the loading state
        if (method === "searchEntries" && args.name === "slowlist") return            // never answers: the list loading state
        if (method === "listEntries" || method === "searchEntries") {
            // Every program has one name and author (meta), so a list row and the open entry of the same program agree. The v-* programs
            // are in the list with the verdict their detail shows; the third-party row (no verdict key) is Carol's entry on pB.
            var rows = [[pA, "deployer"], [pB, "deployer"], [pB, "third-party"], ["v-quantum", "deployer"], ["v-mismatch", "deployer"], ["v-match", "deployer"],
                ["v-stale", "deployer"], ["v-build-failed", "deployer"], ["v-source-unavailable", "deployer"], ["v-unverified", "deployer"]]
            var hm = args.name ? "" : homeMode
            if (hm === "loading") return                                                // never answers: the home loading state
            if (hm === "error") { done("error: sequencer unreachable: connection refused"); return }
            // What each program says about itself: tags for the tiles, a source archive, an IDL or not, and a registration order
            var tagsOf = { "7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA": ["token"], "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh": ["defi", "dex"], "v-quantum": ["identity"],
                "v-mismatch": ["governance"], "v-match": ["wallet", "token"], "v-stale": ["infra"], "v-build-failed": ["example"], "v-source-unavailable": ["not-on-the-list"], "v-unverified": [] }
            var archived = { "7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA": 1, "v-match": 1, "v-mismatch": 1 }
            var noIdl = { "v-stale": 1, "v-build-failed": 1, "v-unverified": 1 }
            var es = rows.map(function (r, i) {
                var m = meta(r[0]), e = entry(r[1], r[0], r[1] === "deployer" ? m[0] : tpName(r[0]), r[1] === "deployer" ? m[1] : "Carol")
                e.tags = r[1] === "deployer" ? tagsOf[r[0]] : ["example"]; e.seq = 4 + 2 * i
                if (archived[r[0]] && r[1] === "deployer") { e.source_cid = "zDvZRsourceArchiveCid"; e.source_sha256 = hex64 }
                if (noIdl[r[0]]) { e.idl_cid = ""; e.idl_sha256 = null }
                if (args.name !== "nokey" && i !== 2) e.verdict = verdictOf(r[0])   // i = 2: the key is missing. v-quantum: an unknown name
                if (r[1] === "third-party") { e.no_program = false; e.idl_cid = ""; e.listing_cid = "cid-tp"; e.listing_sha256 = hex64; e.icon_cached = false }   // no IDL: the "IDL available" chip drops it. Its own icon is never a card's face
                else if (pointers[r[0]]) { e.listing_cid = pointers[r[0]]; e.listing_sha256 = hex64; e.icon_cached = r[0] === pA }
                return e
            })
            if (hm === "empty") es = []
            if (hm === "oldcore") es.forEach(function (e) { delete e.verdict })
            if (hm === "noicons") es.forEach(function (e) { e.listing_cid = ""; e.listing_sha256 = ""; e.icon_cached = false })
            if (args.name === "tp") es = es.filter(function (e) { return e.kind === "third-party" })   // only third-party rows: "Deployer only" empties the list
            if (args.name === "zzz") es = []
            if (args.name === "carol") { var cr = entry("third-party", "v-match", tpName("v-match"), "Carol"); cr.verdict = "unverified"; es = [cr] }   // a search by author: the deployer's row (v-match is a match) is not in the list
            if (args.name === "boom") { done("error: sequencer unreachable: connection refused"); return }
            if (args.name === "nourl") { done("error: no sequencer URL is set: set sequencer_url (Settings in the app, `lez-registry config` in the CLI)"); return }
            if (args.name === "layoutold") { done("error: unsupported layout version 1"); return }   // a registry (or a stale local chain) behind this module
            if (args.name === "layoutnew") { done("error: unsupported layout version 9"); return }   // a registry ahead of this module
            if (args.name === "weird") { done("error: <b>registry</b> reply could not be decoded: " + "x".repeat(90)); return }
            // "cache*" names answer from the local index until the list is refreshed (`full: true`): "cacheslow" never answers a refresh
            // (the busy state), "cachefail" answers it with an error, "cache" with a live list.
            if (args.full === true && args.name === "cacheslow") return
            if (args.full === true && args.name === "cachefail") { done("error: sequencer unreachable: connection refused"); return }
            done({ source: (/^cache/.test(args.name || "") || hm === "cache") && args.full !== true ? { cache_age_secs: 7300 } : "live", count: es.length, entries: es })
        } else if (method === "resolveProgram") {
            if (args.program === "nothing") { done({ registered: false, entry: null, kind: null, freshness: "no-program", third_party_count: 0, header_immutable: false, unsupported_layout: null, idl: { status: "not-configured" }, source: "live", label: { text: "x", kind: "unregistered", freshness: "no-program", verified: false } }); return }
            if (args.program === "nourl") { done("error: no sequencer URL is set: set sequencer_url (Settings in the app, `lez-registry config` in the CLI)"); return }
            if (args.program.indexOf("tponly") === 0) { done({ registered: false, entry: null, kind: null, freshness: "unknown", third_party_count: 2, header_immutable: true, unsupported_layout: null, idl: { status: "not-configured" }, source: "live", label: { text: "x", kind: "unregistered", freshness: "unknown", verified: false } }); return }   // third-party entries only
            if (args.program === "bad") { done("error: sequencer unreachable: connection refused"); return }
            if (args.program === "layout-old") { done({ registered: false, entry: null, kind: null, freshness: "unknown", third_party_count: 0, header_immutable: false, unsupported_layout: 1, idl: { status: "not-configured" }, source: "live", label: { text: "x", kind: "unregistered", freshness: "unknown", verified: false } }); return }
            if (args.program === "layout") { done({ registered: false, entry: null, kind: null, freshness: "unknown", third_party_count: 0, header_immutable: false, unsupported_layout: 9, idl: { status: "not-configured" }, source: "live", label: { text: "x", kind: "unregistered", freshness: "unknown", verified: false } }); return }
            var old = args.program.indexOf("v-oldcore") === 0      // older core: no verdict, no local_result
            var v = old ? (args.program === "v-oldcore" ? "match" : "unverified") : args.program === "hostile" ? "match" : verdictOf(args.program)
            var good = v !== "unverified" && args.program !== "hostile" || args.program === "v-unverified"   // good: the IDL is available
            var e = entry("deployer", args.program, meta(args.program)[0], meta(args.program)[1])
            if (pointers[args.program]) { e.listing_cid = pointers[args.program]; e.listing_sha256 = hex64 }
            var fresh = v === "stale" || args.program === "stale" ? "stale" : args.program === "cached" ? "unknown" : "fresh"
            var idl = args.program === "idl-hash" ? { status: "hash-mismatch", reason: "content does not match the on-chain SHA-256" } : args.program === "hostile" ? { status: "available", idl: hostileIdl } : good || args.program === "plain" ? { status: "available", idl: idlDoc } : args.program === "stale" ? { status: "unresolvable", reason: "storage node has no such content" } : { status: "parse-error", reason: "expected value at line 1 column 1" }
            if (args.program === "hostile") {   // untrusted chain text: markup, a very long name, no spaces
                e.name = "<b>bold</b><img src='http://127.0.0.1:9/x.png'/> " + "very-long-program-name-without-breaks-".repeat(5)
                e.author_label = "<i>Mallory</i>"; e.version = "<u>9.9.9</u>"
                e.description = "<h1>Not a heading</h1> <a href='http://example.org'>not a link</a> " + "unbroken".repeat(30)
                e.tags = ["<b>x</b>", "a-tag-with-no-breaks-" + "z".repeat(60)]
                e.build.builder = "<b>builder</b> " + "x".repeat(80)
            }
            var lab = { text: e.name, kind: "deployer", freshness: fresh, verified: v === "match" }
            var reply = { registered: true, entry: e, kind: "deployer", freshness: fresh, third_party_count: 1, header_immutable: false, unsupported_layout: null,
                idl: idl, source: args.program === "cached" || args.program === "v-match-cache" ? { cache_age_secs: 7300 } : "live", label: lab }
            if (!old) { lab.verdict = v; reply.local_result = localResult(v, args.program) }
            done(reply)
        } else if (method === "getListing") {
            done(listing(args.cid, args.size || 128))
        } else if (method === "localMark") {   // docs/integrate.md "Local verdict": { mark, verdict, result }, key program:author when `author` is given
            if (args.author === undefined) { done({ mark: null, verdict: verdictOf(args.program), result: localResult(verdictOf(args.program), args.program) }); return }
            if (args.program === "tp-oldcore") { done("error: unknown method `localMark`"); return }   // a core that cannot answer for an author
            // The third-party entry has its own record, never the deployer's: v-match is unverified for Carol, v-mismatch is a match, v-stale is stale
            var tv = args.program === "v-mismatch" ? "match" : args.program === "v-stale" ? "stale" : "unverified"
            var tr = localResult(tv, args.program)
            done({ mark: tv === "match" ? { image_id: tr.image_id, commit: tr.commit, builder: tr.builder, at_ms: tr.at_ms } : null, verdict: tv, result: tr })
        } else if (method === "thirdPartyEntries") {
            if (args.program === "tponly-bad") { done("error: sequencer unreachable: connection refused"); return }
            var tps = [entry("third-party", args.program, tpName(args.program), "Carol")]
            tps[0].idl_cid = args.program === pB ? "" : tps[0].idl_cid
            tps[0].listing_cid = "cid-tp"; tps[0].listing_sha256 = hex64   // Carol's own icon: drawn at 40 px in her row and on her own page, never as the program's face
            if (args.program !== "v-stale") { var dv = entry("third-party", args.program, meta(args.program)[0], "Dave"); dv.author = "5HdTq9WkXvEhRcDf8LmQw2YtHn6VxKp3ZsBe4JaGuTqM"; dv.registered_at_ms = 1759000000000; dv.version = "1.1.0"; dv.tags = ["example"]; tps.push(dv) }   // same name and image, other version and tags: "differs" says which
            if (args.program === "tponly") tps.push(entry("third-party", args.program, "counter docs", "Dave"))
            done({ count: tps.length, entries: tps })
        }
        else if (method === "getConfig")
            done({ config: cfgFresh ? freshCfg : cfg, config_path: "/home/user/.config/lez-registry/config.json" })
        else if (method === "setConfig") {
            if (args.registry_id === "bad") { done("error: registry_id: invalid base58"); return }
            cfg = args; cfgFresh = false; done({ config: cfg, config_path: "/home/user/.config/lez-registry/config.json" })
        } else done("error: mock has no " + method)
    }
    property bool cfgFresh: false   // getConfig answers like a fresh install: no sequencer URL, no registry ID, nothing set
    readonly property var freshCfg: ({ sequencer_url: "", storage_ctl: null, storage_ctl_dir: null, registry_id: "",
        allow_git: false, allow_crates_io: false, allow_image_pull: false, trusted_publishers: [] })
    property var cfg: ({ sequencer_url: "http://127.0.0.1:3040", storage_ctl: null, storage_ctl_dir: null, registry_id: pA,
        allow_git: false, allow_crates_io: true, allow_image_pull: false, trusted_publishers: [pB, "9QmZx3LdKe7RtVw2YpHn5BsJcUf4GaXq8TrNk6MbWvEs"] })
    // Names a validated list must refuse (markup, an odd character, a very long identifier) beside two it must draw (one with a { defined } type).
    readonly property var hostileIdl: ({ version: "0.1.0", name: "<b>x</b>", instructions: [
        { name: "<b>bold</b><img src='http://127.0.0.1:9/x.png'/>", args: [] },
        { name: "transfer_" + "very_long_".repeat(4), args: [{ name: "<i>amount</i>", type: "u8" }, { name: "to", type: "account_id" }, { name: "kind", type: { defined: "Kind" } }, { name: "opaque", type: { vec: "u8" } }] },
        { name: "not ok", args: [] }] })
    readonly property var idlDoc: { var ins = []; for (var i = 0; i < 6; i++) ins.push({ name: "increment_" + i, accounts: [{ name: "counter", writable: true }, { name: "owner", signer: true }], args: [{ name: "by", type: "u64" }] })
        return { version: "0.1.0", name: "counter", instructions: ins } }

    property Item view   // created with `mock` as an initial property, so the first load already uses it
    Component.onCompleted: {
        var c = Qt.createComponent(args[0])
        if (c.status !== Component.Ready) { console.warn(c.errorString()); Qt.quit(); return }
        view = c.createObject(win, { mock: win.mock, width: win.width, height: win.height })
        shot()
    }
    // Each step: [name, height, docs name or "", setup]. A step's setup runs first, then the page settles and is shot.
    // The tall shots show the lower part of a page (IDL, third-party list, verify block) without scrolling.
    // `docs` names the seven committed README shots (wide only).
    function find(it, ok) {   // first descendant that satisfies ok()
        for (var k = 0; k < it.children.length; k++) {
            var c = it.children[k]
            if (ok(c)) return c
            var d = find(c, ok)
            if (d) return d
        }
        return null
    }
    function filt(d, i, v) { var f = find(view, function (c) { return c.deployerOnly !== undefined }); if (f) { f.deployerOnly = d; f.idlOnly = i; f.verifiedOnly = v } }
    function search(q) { filt(false, false, false); var t = find(view, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined }); if (t) t.text = q }
    function focusList() { var l = find(view, function (c) { return c.keyNavigationEnabled !== undefined && c.model !== undefined }); if (l) l.forceActiveFocus() }
    // Opens the first third-party row of the open entry once its list has loaded (the list answers async).
    // Presses Refresh on the list once the cache answer has loaded.
    Timer { id: refresher; interval: 450; onTriggered: { var l = find(view, function (c) { return c.refreshing !== undefined && c.deployerOnly !== undefined }); if (l) l.load(true) } }
    function refresh(q) { return function () { search(q); go("")(); refresher.restart() } }
    Timer { id: opener; interval: 500; onTriggered: { var r = find(view, function (c) { return c.objectName === "thirdPartyRow" }); if (r) r.openIt() } }
    function settings() { return find(view, function (c) { return c.dirty !== undefined && c.savedDraft !== undefined }) }
    function fresh(on) { return function () { cfgFresh = on; go("", "settings")(); settings().load() } }
    function typeInto(name, text) { var t = find(view, function (c) { return c.name === name && c.placeholder !== undefined }); if (t) t.text = text }
    function third(sel) { return function () { go(sel)(); opener.restart() } }
    function ep() { return find(view, function (c) { return c.viewing !== undefined && c.showBack !== undefined && c.showTab !== undefined }) }
    function go(sel, v) { return function () { view.view = v || "registry"; view.selected = sel; var e = ep(); if (e) { e.openSections = {}; e.showTab("overview") } } }
    function tab(sel, id) { return function () { go(sel)(); ep().showTab(id) } }   // the entry of `sel` with one tab open (an expanded section when stacked)
    // The registry page, and its two modes. `tbl(f)` and `crd(f)` run f in the Table or the Cards mode with the default list (homeMode ""),
    // then reload it, so a step never shows the rows of the one before. `home(m)` is the store home in the state `m`.
    function pg() { return find(view, function (c) { return c.refreshing !== undefined && c.deployerOnly !== undefined }) }
    function tbl(f) { return function () { homeMode = ""; pg().clearAll(); pg().mode = "table"; pg().sort = "newest"; f(); pg().load() } }
    function crd(f) { return function () { homeMode = ""; pg().clearAll(); pg().mode = "cards"; pg().sort = "newest"; f(); pg().load() } }
    function home(m) { return function () { homeMode = m; pg().clearAll(); pg().mode = "cards"; go("")(); pg().load() } }
    function tagTile(t) { return function () { pg().showTag(t) } }
    function shelf(id) { return function () { pg().showShelf(id) } }
    readonly property int tall: 1900
    readonly property var full: [
        ["01-list", 800, "01-search", home("")],                                      // the store home (README 01-search.png)
        ["01b-list-table", 800, "", tbl(function () { search(""); go("")() })],        // the table: today's list
        ["01c-results-cards", 800, "", crd(function () { search("counter"); go("")() })],   // a query: one card for each program
        ["02-list-empty", 800, "", crd(function () { search("zzz") })],
        ["03-list-error", 800, "", crd(function () { search("boom") })],
        ["03b-list-loading", 800, "", crd(function () { search("slowlist") })],   // placeholder rows, "Reading the chain"
        ["03c-list-error-no-url", 800, "", crd(function () { search("nourl") })],
        ["03d-list-error-other", 800, "", crd(function () { search("weird") })],  // generic sentence, raw text as PlainText
        ["04-entry-verified", tall, "04-entry-verified", crd(function () { search(""); go(pA)() })],
        ["04b-entry-idl-available", tall, "02-entry-idl-available", go("plain")],
        ["05-entry-idl-unavailable", tall, "03-entry-idl-unavailable", go(pB)],
        ["06-entry-stale-idl-unresolvable", tall, "", go("stale")],
        ["06b-entry-mismatch", tall, "07-entry-mismatch", go("v-mismatch")],
        ["06c-entry-build-failed", tall, "", go("v-build-failed")],
        ["06d-entry-source-unavailable", tall, "", go("v-source-unavailable")],
        ["06e-entry-unverified", tall, "", go("v-unverified")],
        ["06f-entry-stale-verdict", tall, "", go("v-stale")],
        ["06g-entry-old-core-match", tall, "", go("v-oldcore")],
        ["06h-entry-old-core-unverified", tall, "", go("v-oldcore-unverified")],
        ["06i-entry-unknown-verdict", tall, "", go("v-quantum")],
        ["06j-entry-match-cache", tall, "", go("v-match-cache")],
        ["06k-entry-fold-600", 600, "", go("v-mismatch")],      // the verdict must be in view with no scrolling
        ["06m-entry-third-party", tall, "", third("v-match")],   // banner "by Carol, who did not deploy this program"
        ["06n-entry-third-party-own-match", tall, "", third("v-mismatch")],   // deployer: mismatch. Carol's entry: match
        ["06o-entry-third-party-stale", tall, "", third("v-stale")],         // deployer and entry: stale
        ["06p-entry-third-party-old-core", tall, "", third("tp-oldcore")],   // localMark cannot answer: unverified, nothing checked
        ["06q-list-author-search", 800, "", tbl(function () { search("carol"); go("v-match")() })],   // only Carol's row, open on v-match: it must say "Not verified", not the deployer's "Verified match"
        ["06l-list-old-core", 800, "", tbl(function () { search("nokey"); go("")() })],
        ["07-entry-cached-unknown", tall, "", go("cached")],
        ["08-entry-hostile-text", tall, "", go("hostile")],
        ["09-entry-loading", 800, "", go("slow")],
        ["10-entry-error", 800, "", go("bad")],
        ["10b-entry-error-no-url", 800, "", go("nourl")],
        ["10c-entry-idl-hash-mismatch", tall, "", go("idl-hash")],
        ["11-entry-no-entry", 800, "", go("nothing")],
        ["12-entry-unsupported-layout", 800, "", go("layout")],
        ["12b-entry-unsupported-layout-old", 800, "", go("layout-old")],   // an older layout: Open Settings, no Retry
        ["03e-list-error-layout-new", 800, "", crd(function () { search("layoutnew"); go("")() })],   // a list call that reports a newer layout in its text: no buttons
        ["03f-list-error-layout-old", 800, "", crd(function () { search("layoutold"); go("")() })],
        ["11b-entry-third-party-only", tall, "", go("tponly")],   // no deployer entry: Carol's entry opens, banner says so
        ["11c-entry-third-party-only-unread", 800, "", go("tponly-bad")],   // the third-party entries could not be read
        ["13-settings", 1200, "05-settings", go("", "settings")],
        ["13b-settings-fresh", 1200, "", fresh(true)],     // nothing set: hints in italic plus "Not set" lines
        ["13c-settings-dirty", 1200, "", function () { fresh(false)(); typeInto("Sequencer URL", "http://127.0.0.1:3041") }],   // "Unsaved changes"
        ["13d-settings-saved", 1200, "", function () { settings().save() }],   // "Saved" for 2 s
        ["14-about", 1500, "06-about", go("", "about")]
    ]
    // matrix: the list and the six verdicts, shot at 360, 560, 720 and 1000 px wide (360 only has to not break).
    readonly property int mtall: width < 600 ? 2700 : 2100
    readonly property var matrix: [
        ["list", 900, "", tbl(function () { search(""); go("")() })],
        ["list-selected", 900, "", tbl(function () { search(""); go(pB)() })],             // open entry: split layouts only. Detail verdict wins on its row
        ["list-cache", 900, "", tbl(function () { search("cache"); go("")() })],
        ["list-cache-refreshing", 900, "", tbl(refresh("cacheslow"))],   // Refresh pressed, no answer yet: "Refreshing from the chain", the link says "Refreshing", rows stay
        ["list-cache-refresh-failed", 900, "", tbl(refresh("cachefail"))],   // the earlier rows stay, a red line says the refresh failed
        ["list-cache-refreshed", 900, "", tbl(refresh("cache"))],   // live again: the plain count line
        ["list-old-core", 900, "", tbl(function () { search("nokey"); go("")() })],   // no verdict key: no trust column, no "Verified here" chip
        ["list-author-search", 900, "", tbl(function () { search("carol"); go("v-match")() })],   // Carol's row selected, own verdict "Not verified" beside the deployer's match
        ["list-filtered", 900, "", tbl(function () { search(""); go("")(); filt(false, true, true) })],   // two active chips, the count line says "of"
        ["list-filtered-empty", 900, "", tbl(function () { search("tp"); go("")(); filt(true, false, false) })],
        // The store (Cards, the default): the home in each state, then the results as cards. Part B4 and B5.
        ["home", 1700, "", home("")],
        ["home-noicons", 1700, "", home("noicons")],             // no program names a listing: every card draws its program mark
        ["home-old-core", 1700, "", home("oldcore")],            // no `verdict` key: no trust mark, no Verified shelf, no verified count
        ["home-cache", 1700, "", home("cache")],                 // a cache answer: "Not live" banner, verdict words say "on file"
        ["home-empty", 900, "", home("empty")],
        ["home-loading", 900, "", home("loading")],
        ["home-error", 900, "", home("error")],
        ["results-cards", 1500, "", crd(function () { search("counter"); go("")() })],
        ["results-cards-chips", 900, "", crd(function () { search(""); go("")(); filt(false, true, true) })],   // two chips on: "of" in the count line
        ["results-cards-tag", 900, "", crd(function () { go("")(); tagTile("token")() })],
        ["results-cards-shelf", 900, "", crd(function () { go("")(); shelf("source")() })],
        ["results-cards-claim", 900, "", crd(function () { search("tp"); go("")() })],      // a search that only Carol's claim matches: the card keeps its deployer entry, with "Match in another description"
        ["results-cards-sort-name", 900, "", crd(function () { search(""); go("")(); filt(false, true, false); pg().sort = "name" })],   // Sort by: Name A to Z (a chip is on, so these are results, not the home)
        ["results-table-sort-name", 900, "", tbl(function () { search("counter"); go("")(); pg().sort = "name" })],
        ["results-cards-cache", 1500, "", crd(function () { search("cache"); go("")() })],
        ["results-cards-empty", 900, "", crd(function () { search("zzz"); go("")() })],
        ["results-table", 900, "", tbl(function () { search("counter"); go("")() })],        // the same query as a table: one row for each entry
        ["entry-match", mtall, "", go("v-match")],
        ["entry-mismatch", mtall, "", go("v-mismatch")],
        ["entry-stale", mtall, "", go("v-stale")],
        ["entry-build-failed", mtall, "", go("v-build-failed")],
        ["entry-source-unavailable", mtall, "", go("v-source-unavailable")],
        ["entry-unverified", mtall, "", go("v-unverified")],
        ["entry-match-cache", mtall, "", go("v-match-cache")],   // neutral plate: "Match on file, not checked live", no toothed seal
        ["entry-third-party", mtall, "", third("v-match")],
        ["entry-third-party-own", mtall, "", third("v-mismatch")],
        ["entry-third-party-only", mtall, "", go("tponly")],
        ["entry-third-party-old-core", mtall, "", third("tp-oldcore")],
        ["settings-fresh", 1500, "", fresh(true)],
        ["settings-dirty", 1500, "", function () { fresh(false)(); typeInto("Sequencer URL", "http://127.0.0.1:3041") }],
        ["entry-long-id", mtall, "", go(pA)],   // a real 44-char program ID: the verify command and the ID fields break evenly. Icon, listing text and links
        ["entry-wide", mtall, "", crd(function () { go(pA)() })],   // Cards mode: the detail has the whole width, so from a 1000 px window the facts column sits beside the tabs
        ["entry-wide-claim", mtall, "", crd(function () { go("v-match")(); opener.restart() })],   // the same, with Carol's entry open
        ["entry-text-only", mtall, "", go("plain")],             // a listing with text and no icon: the mark, the text
        ["entry-listing-down", mtall, "", go("v-mismatch")],     // the storage node does not answer: one fixed sentence, the plate is as before
        ["entry-listing-mismatch", mtall, "", go("v-quantum")],  // hash mismatch: "not shown"
        ["entry-tab-interface", mtall, "", tab(pA, "interface")],
        ["entry-tab-source", mtall, "", tab(pA, "source")],
        ["entry-tab-versions", mtall, "", tab(pA, "versions")],
        ["entry-tab-registrations", mtall, "", tab(pA, "registrations")],      // the deployer's entry, then Carol and Dave, each with its own verdict
        ["entry-tab-registrations-claim", mtall, "", function () { tab(pA, "registrations")(); opener.restart() }],   // Carol's entry open, back on the Registrations tab
        ["list-error", 900, "", tbl(function () { search("boom"); go("")() })],
        ["list-loading", 900, "", tbl(function () { search("slowlist"); go("")() })],   // after list-error: that left no rows, so placeholders stand in
        ["entry-loading", 900, "", go("slow")],
        ["entry-error", 900, "", go("bad")],
        ["entry-error-no-url", 900, "", go("nourl")],
        ["entry-unsupported-layout", 900, "", go("layout")],
        ["entry-unsupported-layout-old", 900, "", go("layout-old")],
        ["results-cards-layout-new", 900, "", crd(function () { search("layoutnew"); go("")() })],
        ["results-cards-layout-old", 900, "", crd(function () { search("layoutold"); go("")() })],
        ["results-table-empty", 900, "", tbl(function () { search("zzz"); go("")() })],           // nothing matches: Clear search and how a program gets here
        ["entry-idl-invalid", mtall, "", go(pB)],
        ["entry-hostile", mtall, "", go("hostile")],
        ["list-focus", 900, "", tbl(function () { search(""); go("")(); focusList() })]   // last: keyboard focus ring on the current row
    ]
    // cards: the program card and the shelf (scripts/ui-cards.qml is the view), at 360, 560 and 1000 px
    readonly property var cards: [
        ["cards-shelves", width < 600 ? 1700 : 1200, "", function () {}],
        ["cards-on-file", width < 600 ? 1700 : 1200, "", function () { view.fromCache = true }],   // a cache answer: "on file" words, no state colour
        ["cards-focus", width < 600 ? 1700 : 1200, "", function () { view.fromCache = false; view.focusFirst() }]
    ]
    readonly property var plan: mode === "cards" ? cards : mode === "matrix" ? matrix : full
    property int at: 0
    function shot() {
        var st = plan[at++]
        st[3]()
        view.height = st[1]
        settle.restart()
    }
    Timer { id: settle; interval: 800; onTriggered: {
        var st = plan[at - 1]
        view.grabToImage(function (r) {
            r.saveToFile(out + "/" + tag + "-" + st[0] + ".png")
            if (tag === "wide" && st[2] !== "") r.saveToFile(docs + "/" + st[2] + ".png")
            if (at < plan.length) shot(); else Qt.quit()
        })
    } }
}
