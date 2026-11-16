// QtTest of the author icon path (scripts/ui-shots.sh runs it with qmltestrunner): the base64 decoder (a vector with bytes above 127
// and 0), the Canvas icon (pixels read back with getImageData), the fallback mark, and the listing queue of IconLoader: one call in
// flight, icon_cached first, no fetch without a cid, a kept answer is never asked again, never again after two failures.
import QtQuick
import QtTest
import "../modules/lez_registry_ui/qml"
import "../modules/lez_registry_ui/qml/components"
import "../modules/lez_registry_ui/qml/Icons.js" as Icons
import "../modules/lez_registry_ui/qml/Store.js" as Store
import "ui-icon-fixtures.js" as Fx

Item {
    id: win
    width: 400; height: 300
    Theme { id: th }
    // a fake core: `answers` maps a cid to the reply; with `hold` the answers wait in `held` until the test sends them
    property var answers: ({})
    property var calls: []
    property bool hold: false
    property var held: []
    property int inflight: 0
    property int maxInflight: 0
    function core(method, args, done) {
        win.calls.push({ method: method, cid: args.cid, sha256: args.sha256, size: args.size })
        win.inflight++; win.maxInflight = Math.max(win.maxInflight, win.inflight)
        var send = function () { win.inflight--; done(win.answers[args.cid]) }
        if (win.hold) win.held.push(send); else send()
    }
    function listing(o) { var l = { status: "available", reason: null, icon: null, icon_status: "none", icon_reason: null, description: "", links: [], screenshots: 0, cached: false }; for (var k in o) l[k] = o[k]; return { listing: l } }
    function failed(status) { return listing({ status: status, reason: "x" }) }
    function row(cid, cached) { return { listing_cid: cid, listing_sha256: "00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff", icon_cached: cached === true } }
    function entry(kind, cid) { return { kind: kind, program: "P" + kind, author: "a", name: "counter", version: "1.0.0", author_label: "Alice", description: "First line.\nSecond line.", seq: 1, listing_cid: cid, listing_sha256: "00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff", verdict: "match" } }
    Component { id: loaderC; IconLoader { core: win.core } }
    IconLoader { id: shared; core: win.core }   // outlives the cards of a test: a card releases its ask when it is destroyed
    Component { id: cardC; ProgramCard { theme: th; width: 330 } }
    Component { id: iconC; ProgramIcon { theme: th } }

    TestCase {
        name: "icons"; when: windowShown
        function init() { win.answers = {}; win.calls = []; win.hold = false; win.held = []; win.inflight = 0; win.maxInflight = 0 }
        function find(it, ok) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (ok(c)) return c; var d = find(c, ok); if (d) return d } return null }
        function bytesEqual(a, b) { if (a === null || a.length !== b.length) return false; for (var i = 0; i < a.length; i++) if (a[i] !== b[i]) return false; return true }

        function test_base64_vectors() {
            verify(bytesEqual(Icons.b64decode("AAF/gP/+AArI"), [0, 1, 127, 128, 255, 254, 0, 10, 200]))
            verify(bytesEqual(Icons.b64decode("/w=="), [255])); verify(bytesEqual(Icons.b64decode("/w"), [255]))   // padding is optional
            verify(bytesEqual(Icons.b64decode("AP8="), [0, 255])); verify(bytesEqual(Icons.b64decode("gACA"), [128, 0, 128]))
            verify(bytesEqual(Icons.b64decode("AA\nF/gP/+AArI"), [0, 1, 127, 128, 255, 254, 0, 10, 200]))   // white space is skipped
            compare(Icons.b64decode("AA*A"), null)                                                       // anything else is refused
            compare(Icons.b64decode("").length, 0)
            var px = Fx.bytes("gradient", 64)                                                              // the encoder of the fixtures and the decoder agree on 16 KB
            verify(bytesEqual(Icons.b64decode(Fx.b64encode(px)), px))
        }

        function test_decode_icon_checks() {
            var ok = listing({ icon: Fx.icon("gradient", 32), icon_status: "ok" }).listing
            var d = Icons.decodeIcon(ok)
            compare(d.w, 32); compare(d.data.length, 32 * 32 * 4)
            compare(d.data[(5 * 32 + 7) * 4 + 1], Fx.pixel("gradient", 32, 7, 5)[1])
            compare(Icons.decodeIcon(listing({ icon: Fx.icon("gradient", 32), icon_status: "invalid" }).listing), null)   // failure word: no pixels
            compare(Icons.decodeIcon(listing({ icon: Fx.icon("gradient", 32), icon_status: "weird" }).listing), null)     // unknown word: no pixels
            compare(Icons.decodeIcon(listing({ status: "hash-mismatch", icon: Fx.icon("gradient", 32), icon_status: "ok" }).listing), null)
            compare(Icons.decodeIcon(listing({ status: "weird", icon: Fx.icon("gradient", 32), icon_status: "ok" }).listing), null)
            var clipped = Fx.icon("gradient", 32); clipped.rgba = clipped.rgba.slice(0, 100)
            compare(Icons.decodeIcon(listing({ icon: clipped, icon_status: "ok" }).listing), null)                           // byte count is not w*h*4
            compare(Icons.decodeIcon(listing({ icon: { w: 32, h: 16, rgba: "AAAA" }, icon_status: "ok" }).listing), null)   // not square
            compare(Icons.decodeIcon(listing({ icon: null, icon_status: "ok" }).listing), null)
        }

        function test_canvas_draws_the_pixels() {
            var pi = createTemporaryObject(iconC, win, { program: "P", size: 48 })
            verify(!pi.authorIcon)
            verify(find(pi, function (c) { return c.cells !== undefined && c.visible }) !== null)   // no icon: the program mark
            pi.icon = Icons.decodeIcon(listing({ icon: Fx.icon("gradient", 128), icon_status: "ok" }).listing)
            verify(pi.authorIcon)
            tryVerify(function () { return pi.paints > 0 })
            var c = pi.canvas.getContext("2d")
            var at = [[127, 127], [64, 32], [10, 100], [127, 0], [0, 127]]
            for (var i = 0; i < at.length; i++) {
                var got = c.getImageData(at[i][0], at[i][1], 1, 1).data, want = Fx.pixel("gradient", 128, at[i][0], at[i][1])
                compare(got[0], want[0]); compare(got[1], want[1]); compare(got[2], want[2]); compare(got[3], want[3])
            }
            compare(c.getImageData(1, 1, 1, 1).data[3], 0)   // the transparent corner stays transparent
            var ch = createTemporaryObject(iconC, win, { program: "P", size: 40, icon: Icons.decodeIcon(listing({ icon: Fx.icon("checker", 64), icon_status: "ok" }).listing) })
            tryVerify(function () { return ch.paints > 0 })
            var d = ch.canvas.getContext("2d").getImageData(0, 0, 1, 1).data, w = Fx.pixel("checker", 64, 0, 0)
            compare(d[0], w[0]); compare(d[1], w[1]); compare(d[2], w[2])
            pi.icon = null                                    // an icon that goes away: the mark again
            verify(!pi.authorIcon)
        }

        function test_no_fetch_without_a_cid() {
            var l = createTemporaryObject(loaderC, win)
            l.request(row(""), 64); l.request({}, 64); l.request({ listing_cid: "c" }, 64)   // no cid, no row keys, no hash
            wait(50); compare(win.calls.length, 0)
            win.answers["c"] = listing({})
            l.request(row("c"), 64); tryCompare(win.calls, "length", 1)
            compare(win.calls[0].method, "getListing"); compare(win.calls[0].size, 64)
        }

        function test_kept_answer_is_never_asked_twice() {
            var l = createTemporaryObject(loaderC, win)
            win.answers["g"] = listing({ icon: Fx.icon("gradient", 64), icon_status: "ok", description: "hi" })
            l.request(row("g"), l.cardSize); tryCompare(win.calls, "length", 1)
            l.request(row("g"), l.cardSize); l.request(row("g"), 32); wait(50)
            compare(win.calls.length, 1)
            compare(l.peek("g").description, "hi"); verify(bytesEqual(l.peek("g").icon.data.slice(0, 4), Fx.pixel("gradient", 64, 0, 0)))
            win.answers["g"] = listing({ icon: Fx.icon("gradient", 128), icon_status: "ok" })
            l.request(row("g"), l.detailSize); tryCompare(win.calls, "length", 2)   // the detail page wants 128: one more call
            compare(win.calls[1].size, 128); compare(l.peek("g").icon.w, 128)
            l.request(row("g"), l.cardSize); wait(50); compare(win.calls.length, 2)
        }

        function test_two_failures_then_never_again() {
            var l = createTemporaryObject(loaderC, win)
            var words = ["not-found", "storage-unavailable"]
            for (var i = 0; i < words.length; i++) {
                var cid = "f" + i, n0 = win.calls.length
                win.answers[cid] = failed(words[i])
                l.request(row(cid), 64); tryCompare(win.calls, "length", n0 + 1)
                compare(l.peek(cid).status, words[i]); compare(l.peek(cid).icon, null)
                l.request(row(cid), 64); tryCompare(win.calls, "length", n0 + 2)   // the first failure may be asked once more
                l.request(row(cid), 64); l.request(row(cid), 128); wait(50)
                compare(win.calls.length, n0 + 2)                                  // two failures: no third call, at any size
            }
        }

        function test_final_answers_are_not_retried() {
            var l = createTemporaryObject(loaderC, win)
            var finals = ["hash-mismatch", "too-large", "invalid", "none", "something-new"]
            for (var i = 0; i < finals.length; i++) {
                win.answers["x" + i] = failed(finals[i])
                l.request(row("x" + i), 64); tryCompare(win.calls, "length", i + 1)
                l.request(row("x" + i), 64); wait(30)
                compare(win.calls.length, i + 1); compare(l.peek("x" + i).icon, null)
            }
        }

        function test_icon_failure_keeps_the_text() {
            var l = createTemporaryObject(loaderC, win)
            win.answers["t"] = listing({ icon_status: "hash-mismatch", icon_reason: "The icon does not match.", description: "Text stays.", links: [{ label: "Docs", url: "https://example.org", host: "example.org" }] })
            l.request(row("t"), 64); tryCompare(win.calls, "length", 1)
            compare(l.peek("t").status, "available"); compare(l.peek("t").description, "Text stays."); compare(l.peek("t").links.length, 1)
            compare(l.peek("t").icon, null); compare(l.peek("t").icon_reason, "The icon does not match.")
        }

        function test_one_in_flight_and_cached_first() {
            var l = createTemporaryObject(loaderC, win)
            win.hold = true
            ;["a", "b", "c", "d"].forEach(function (k) { win.answers[k] = listing({}) })
            l.request(row("a"), 64); l.request(row("b"), 64); l.request(row("c", true), 64); l.request(row("d"), 64)
            wait(30); compare(win.calls.length, 1); compare(win.inflight, 1)           // only a is out
            while (win.held.length > 0 || win.calls.length < 4) { win.held.shift()(); wait(30) }
            compare(win.calls.map(function (c) { return c.cid }).join(""), "acbd")      // the row with its icon on this machine goes before b and d
            compare(win.maxInflight, 1)
        }

        function test_released_ask_is_dropped() {
            var l = createTemporaryObject(loaderC, win)
            win.hold = true; win.answers["a"] = listing({}); win.answers["b"] = listing({})
            l.request(row("a"), 64); l.request(row("b"), 64); l.release("b")
            win.held.shift()(); wait(50)
            compare(win.calls.length, 1)
        }

        function test_older_core_switches_the_loader_off() {
            var l = createTemporaryObject(loaderC, win)
            win.answers["o"] = "error: unknown method `getListing`"
            l.request(row("o"), 64); tryCompare(l, "unsupported", true)
            l.request(row("p"), 64); wait(50); compare(win.calls.length, 1)
        }

        function test_card_icon_rules() {
            var l = shared
            win.answers["dep"] = listing({ icon: Fx.icon("gradient", 64), icon_status: "ok" })
            win.answers["tp"] = listing({ icon: Fx.icon("checker", 64), icon_status: "ok" })
            var dep = createTemporaryObject(cardC, win, { icons: l, group: Store.group([entry("deployer", "dep")])[0] })
            tryVerify(function () { return dep.icon !== null })
            var di = find(dep, function (c) { return c.authorIcon !== undefined })
            verify(di.authorIcon)                                                      // a deployer's icon is the face
            verify(find(dep, function (c) { return c.cells !== undefined && c.visible && c.size === 20 }) !== null)   // and the 20 px mark sits beside the ID
            var claim = createTemporaryObject(cardC, win, { icons: l, group: Store.group([entry("third-party", "tp")])[0] })
            wait(80)
            compare(win.calls.filter(function (c) { return c.cid === "tp" }).length, 0)   // a claim-only card never asks for a listing
            compare(claim.icon, null); verify(!find(claim, function (c) { return c.authorIcon !== undefined }).authorIcon)
            win.answers["gone"] = failed("not-found")
            var dead = createTemporaryObject(cardC, win, { icons: l, group: Store.group([entry("deployer", "gone")])[0] })
            tryVerify(function () { return l.peek("gone") !== null })
            compare(l.peek("gone").status, "not-found")
            compare(dead.icon, null); verify(!find(dead, function (c) { return c.authorIcon !== undefined }).authorIcon)   // storage has no file: the mark, no reason on the card
        }

        function test_card_text_and_keys() {
            var l = shared
            var c = createTemporaryObject(cardC, win, { icons: l, group: Store.group([entry("deployer", "")])[0] })
            compare(c.Accessible.name.indexOf("counter 1.0.0 by Alice, deployer entry, Verified match"), 0)
            compare(Store.oneLiner(c.face.description), "First line.")
            var cc = createTemporaryObject(cardC, win, { icons: l, fromCache: true, group: Store.group([entry("third-party", "")])[0] })
            verify(cc.Accessible.name.indexOf("claim, no deployer entry, Match on file, from the local index, not live") > 0)
            verify(cc.activeFocusOnTab)
            var spy = createTemporaryObject(spyC, win, { target: c, signalName: "activated" })
            c.forceActiveFocus(); keyClick(Qt.Key_Return); compare(spy.count, 1)
            keyClick(Qt.Key_Space); compare(spy.count, 2)
            compare(spy.signalArguments[0][0], "Pdeployer")
            // a 32-byte version stays between the icon and the trust column of a compact card: chain text never sits on the tile or the verdict word
            var g = Store.group([entry("deployer", "")])[0]; g.face.version = "9".repeat(32)
            var cv = createTemporaryObject(cardC, win, { icons: l, compact: true, width: 300, group: g })
            var vt = find(cv, function (x) { return x.text === g.face.version }), tr = find(cv, function (x) { return x.word !== undefined })
            verify(vt.x >= 0); verify(vt.mapToItem(cv, vt.width, 0).x <= tr.x)
        }
        Component { id: spyC; SignalSpy {} }
        // The detail page's text rules: listing text is plain (control and reordering characters dropped, line breaks kept), and a failure is one
        // fixed sentence per word; an unknown word never reads as available.
        function test_listing_text_and_sentences() {
            compare(Icons.plain("a\u202Eb\u2066c\u2069d\u0007e\u0000f\r\ng\rh\ti"), "abcdef\ng\nhi")
            compare(Icons.plain("<b>x</b>"), "<b>x</b>"); compare(Icons.plain(undefined), "")
            compare(Icons.plain("a\u2028b\u2029c\u200Ed\u200Fe\u061Cf"), "a\nb\ncdef")
            compare(Icons.listingSentence("hash-mismatch"), "The listing file does not match the hash on chain. It is not shown.")
            compare(Icons.listingSentence("storage-unavailable"), "The listing file is not available from storage now.")
            compare(Icons.listingSentence("quantum"), "The listing is not shown: this version cannot read it.")
            compare(Icons.iconSentence("ok"), ""); compare(Icons.iconSentence("none"), "")
            compare(Icons.iconSentence("invalid"), "The icon is not shown: it is not a picture this version reads.")
            compare(Icons.iconSentence("quantum"), "The icon is not shown.")
            compare(Store.stamp(1760000000000), "2025-10-09 08:53 UTC"); compare(Store.stamp(0), "")
        }
    }
}
