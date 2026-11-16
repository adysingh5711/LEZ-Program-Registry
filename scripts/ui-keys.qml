// Keyboard check of the search page and the entry page (scripts/ui-shots.sh runs it with qmltestrunner): Tab order, scope
// arrows, chips, "/" and Esc; the store home (cards, tiles, See all, the Cards | Table choice); then the copy buttons (2 s confirm, clipboard text) and a third-party row opening its entry.
import QtQuick
import QtTest
import "../modules/lez_registry_ui/qml"
import "../modules/lez_registry_ui/qml/components"

Item {
    id: win
    width: 700; height: 800
    readonly property string hash: "00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff"
    function entry(kind, label) {
        return { kind: kind, program: "p0", author: "9QmZx3LdKe7RtVw2YpHn5BsJcUf4GaXq8TrNk6MbWvEs", name: "n0", version: "1", author_label: label,
            description: "d", tags: [], image_id: hash, idl_cid: "cid", idl_sha256: hash, source_url: "https://example.org/x", source_commit: hash,
            source_cid: null, source_sha256: hash, build: { builder: "b", manifest_path: "m", bin: "n", features: "", locked: true },
            registered_at_ms: 1760000000000, updated_at_ms: 1761000000000, revision: 3, seq: 1,
            listing_cid: win.listCid, listing_sha256: win.listCid === "" ? "" : hash, icon_cached: false }
    }
    property string listCid: ""        // the listing pointer of the next entries ("" none, "ok", "down", "iconbad")
    // Hostile text in a listing: markup, a reordering character, a control character, a line break
    readonly property string hostile: "<b>bold</b> a\u202Eb\u0007c\nsecond"
    function listing(cid) {
        var l = { status: "available", reason: null, icon: null, icon_status: "none", icon_reason: null, description: hostile,
            links: [{ label: "<i>Docs</i>", url: "https://example.org/docs", host: "example.org" }], screenshots: 2, cached: false }
        if (cid === "down") { l.status = "storage-unavailable"; l.reason = "<b>raw reason</b>"; l.description = ""; l.links = [] }
        if (cid === "iconbad") { l.icon_status = "invalid"; l.icon_reason = "<b>raw</b>" }
        return { listing: l }
    }
    function reply() {
        return { registered: true, entry: entry("deployer", "Alice"), kind: "deployer", freshness: "fresh", third_party_count: 1, header_immutable: false,
            unsupported_layout: null, idl: { status: "available", idl: { name: "n0", instructions: [{ name: "increment", args: [{ name: "by", type: "u64" }] }, { name: "<b>bad</b>", args: [] }] } }, source: "live",
            label: { text: "n0", kind: "deployer", freshness: "fresh", verified: true, verdict: "match" } }   // the deployer's verdict: a match
    }
    property bool tpFail: false
    property bool emptyList: false     // the registry holds nothing: every list call answers no rows
    property bool noListing: false     // an older core: getListing is an unknown method
    property bool hold: false          // a full:true list call is held until the test answers it
    property var held: null
    property var fullCalls: []
    property var marks: []
    property var listAsks: []
    property int listCalls: 0
    property int configReads: 0
    function mock(method, args, done) {
        if (method === "listEntries" || method === "searchEntries") listCalls++
        // Carol's entry has its own record: a mismatch. Never the deployer's match.
        if (method === "localMark") { if (tpFail || args.author === undefined) done(tpFail ? "error: unknown method `localMark`" : { mark: null, verdict: "match", result: null }); else done({ mark: null, verdict: "mismatch", result: null }); win.marks.push(args); return }
        if (method === "getConfig" || method === "setConfig") { if (method === "getConfig") win.configReads++; done({ config: { sequencer_url: "http://x", storage_ctl: null, storage_ctl_dir: null, registry_id: "r", allow_git: false, allow_crates_io: true, allow_image_pull: false, trusted_publishers: [] }, config_path: "/x" }); return }
        if (method === "resolveProgram" && args.program === "tponly") { done({ registered: false, entry: null, kind: null, freshness: "unknown", third_party_count: 2, header_immutable: true, unsupported_layout: null, idl: { status: "not-configured" }, source: "live", label: { text: "x", kind: "unregistered", freshness: "unknown", verified: false } }); return }
        if (method === "getListing") { win.listAsks.push(args.cid); done(win.noListing ? "error: unknown method `getListing`" : listing(args.cid)); return }
        if (method === "resolveProgram") { done(reply()); return }
        if (method === "thirdPartyEntries") { done({ count: 2, entries: [entry("third-party", "Carol"), entry("third-party", "Dave")] }); return }
        if (method !== "listEntries" && method !== "searchEntries") { done("error: no"); return }
        if (args.full === true) { win.fullCalls.push(method); if (win.hold) { win.held = done; return } }
        if (win.emptyList || args.name === "zzz") { done({ source: "live", count: 0, entries: [] }); return }
        if (args.name === "tp") { done({ source: "live", count: 1, entries: [{ kind: "third-party", program: "p0", author: "a", name: "n0 notes", version: "1", author_label: "Carol", idl_cid: "x", verdict: "unverified" }] }); return }
        var es = []
        for (var i = 0; i < 4; i++) es.push({ kind: i === 3 ? "third-party" : "deployer", program: "p" + i, author: "a", name: "n" + i, version: "1", author_label: "A", idl_cid: i === 1 ? "" : "x", verdict: i === 0 ? "match" : "unverified" })
        done({ source: "live", count: 4, entries: es })
    }
    Main { id: m; anchors.fill: parent; mock: win.mock }
    TextEdit { id: sink; visible: false }   // pastes the clipboard back
    TestCase {
        name: "keys"; when: windowShown
        function find(it, ok) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (ok(c)) return c; var d = find(c, ok); if (d) return d } return null }
        function test_all() {
            wait(400)
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            compare(sp.shown.length, 4)
            inp.forceActiveFocus()
            keyClick(Qt.Key_Tab)    // -> scope
            keyClick(Qt.Key_Right); compare(sp.field, "author")
            keyClick(Qt.Key_Left); compare(sp.field, "name")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Space); compare(sp.deployerOnly, true); compare(sp.shown.length, 3)
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Return); compare(sp.idlOnly, true); compare(sp.shown.length, 2)
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Return); compare(sp.verifiedOnly, true); compare(sp.shown.length, 1)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Escape); compare(sp.filtered, false)  // query empty -> clears filters
            compare(sp.shown.length, 4)
            keyClick(Qt.Key_Slash); verify(inp.activeFocus)
            keyClick("a"); keyClick(Qt.Key_Slash); compare(inp.text, "a/")
            keyClick(Qt.Key_Escape); compare(inp.text, "")
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Tab); keyClick(Qt.Key_Space)
            compare(sp.deployerOnly, true)
            keyClick(Qt.Key_Slash); verify(inp.activeFocus)   // from a chip
        }
        function test_z_entry() {
            m.selected = "p0"
            wait(600)
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            // IDL: the instruction list draws names and arguments from validated fields only; markup in a name is left out and counted.
            var idlp = find(ep, function (c) { return c.instructionList !== undefined })
            compare(idlp.instructionList.rows.length, 1); compare(idlp.instructionList.rows[0].name, "increment")
            compare(idlp.instructionList.rows[0].args, "by: u64"); compare(idlp.instructionList.skipped, 1)
            // Copy: Enter on the focused button copies the value as one line; the confirm shows, then goes after 2 s.
            var btn = find(ep, function (c) { return c.what === "Image ID" })
            verify(btn); btn.forceActiveFocus()
            verify(!btn.copied)
            keyClick(Qt.Key_Return)
            verify(btn.copied)
            sink.text = ""; sink.paste(); compare(sink.text, win.hash)
            wait(2300)
            verify(!btn.copied)
            // A third-party row opens that entry under a banner; Esc goes back to the deployer's entry.
            // (adapted for the tabbed page: the rows are on the Registrations tab, so the tab is opened first)
            ep.showTab("registrations"); wait(50)
            var row = find(ep, function (c) { return c.objectName === "thirdPartyRow" })
            verify(row); verify(row.visible); row.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(ep.viewing.author_label, "Carol")
            verify(row.open)   // the open entry's row carries the selected fill
            var banner = find(ep, function (c) { return c.objectName === "thirdPartyBanner" })
            verify(banner.visible)
            compare(banner.said, "by Carol, who did not deploy this program")
            // Trust: the plate shows the verdict of THAT entry (localMark with its author), never the deployer's match.
            var plate = find(ep, function (c) { return c.objectName === "trustPlate" })
            var tl = find(plate, function (c) { return c.sentence !== undefined })
            compare(win.marks[win.marks.length - 1].author, "9QmZx3LdKe7RtVw2YpHn5BsJcUf4GaXq8TrNk6MbWvEs")
            compare(plate.verdict, "mismatch"); compare(tl.title, "Does not match")
            compare(plate.resolved.freshness, "fresh")   // a result verdict came from a live header read: no "Not checked" beside it
            verify(plate.third); compare(ep.trust, "")   // the list row of the program keeps its own verdict
            compare(find(ep, function (c) { return c.unchecked !== undefined && c.expanded !== undefined }).unchecked, true)   // IdlPanel: not checked
            keyClick(Qt.Key_Escape)
            compare(ep.viewing, null)
            verify(!banner.visible)
            compare(plate.verdict, "match"); verify(!plate.third); compare(ep.trust, "match")
            // A core that cannot answer for an author: unverified, and the plain sentence that nothing was checked. Never the deployer's match.
            win.tpFail = true
            row.forceActiveFocus(); keyClick(Qt.Key_Return)
            wait(100)
            compare(plate.verdict, "unverified"); verify(!plate.checked); compare(plate.resolved.freshness, "unchecked")
            verify(tl.sentence.indexOf("Nothing was checked for this author's entry") === 0)
            keyClick(Qt.Key_Escape)
            win.tpFail = false
        }
        // The open entry (p0) has a deployer verdict of match. A search that lists only a third-party row of p0 must not hand it that
        // verdict; with the deployer's row listed, that row takes it.
        function test_zz_rows() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            sp.mode = "table"   // the rows below are the table's: the cards have their own checks at the end
            sp.clearAll(); wait(600)
            inp.text = "tp"; wait(700)
            compare(sp.shown.length, 1)
            var row = find(sp, function (c) { return c.row !== undefined && c.detailVerdict !== undefined })
            compare(sp.detailVerdict, "match")
            compare(sp.selectedRow, 0); compare(row.verdict, "unverified")
            sp.clearAll(); wait(700)
            compare(sp.shown.length, 4); compare(sp.selectedRow, 0)
            row = find(sp, function (c) { return c.row !== undefined && c.row.program === "p0" })
            compare(row.verdict, "match")
        }
        // A program with third-party entries only (resolve: entry null, third_party_count 2) opens the first, never "Nothing is registered".
        function test_zzz_third_party_only() {
            m.selected = "tponly"
            wait(700)
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            verify(ep.viewing !== null); compare(ep.viewing.author_label, "Carol")
            compare(ep.entry.author_label, "Carol")
            var banner = find(ep, function (c) { return c.objectName === "thirdPartyBanner" })
            verify(banner.visible)
            var plate = find(ep, function (c) { return c.objectName === "trustPlate" })
            verify(plate.third); compare(plate.verdict, "mismatch")   // its own localMark, there is no deployer verdict
            var es = find(ep, function (c) { return c.title !== undefined && c.line !== undefined })
            verify(!es.visible)
            keyClick(Qt.Key_Escape)   // no deployer entry to go back to: the third-party entry stays open
            compare(ep.viewing.author_label, "Carol")
        }
        // One filled row at a time: with p0 open and the mouse parked on p2, only p0 has a fill; p2 gets an outline lozenge, no fill.
        function test_zzzz_one_fill() {
            // At this width the list and the detail do not sit side by side: show the list, and mark p0 as open on the page itself.
            m.selected = ""
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            sp.selected = "p0"; sp.clearAll(); wait(700)
            verify(sp.visible)
            var open = find(sp, function (c) { return c.row !== undefined && c.row.program === "p0" })
            var other = find(sp, function (c) { return c.row !== undefined && c.row.program === "p2" })
            verify(open.selected); verify(!other.selected)
            var pt = other.mapToItem(win, other.width / 2, other.height / 2)
            mouseMove(win, pt.x - 20, pt.y - 20); wait(50); mouseMove(win, pt.x, pt.y); wait(150)
            var fill = function (r) { return find(r, function (c) { return c.objectName === "rowFill" }) }
            var loz = function (r) { return find(r, function (c) { return c.objectName === "rowLozenge" }) }
            verify(loz(other).visible); compare(loz(other).color.a, 0); compare(loz(other).border.width, 1)   // outline, not filled
            compare(fill(other).color.a, 0)                                                                   // hover has no fill
            verify(fill(open).color.a > 0); verify(loz(open).color.a > 0)                                     // the open row keeps fill + gold lozenge
            var filled = 0
            for (var i = 0; i < sp.shown.length; i++) {
                var r = find(sp, function (c) { return c.row !== undefined && c.row.program === "p" + i })
                if (fill(r).color.a > 0) filled++
            }
            compare(filled, 1)
            mouseMove(win, 5, 5)
        }
        // Hover never fills a chip or a scope segment; the tabs, the open row and the scope group say what they are to a screen reader.
        function test_zzzzzz_hover_and_a11y() {
            m.selected = ""
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            sp.selected = "p0"; sp.clearAll(); wait(700)
            var chip = find(sp, function (c) { return c.text === "Deployer only" && c.on !== undefined })
            var pt = chip.mapToItem(win, chip.width / 2, chip.height / 2)
            mouseMove(win, pt.x - 20, pt.y); wait(50); mouseMove(win, pt.x, pt.y); wait(150)
            var box = find(chip, function (c) { return c.border !== undefined && c.border.width === 1 })
            compare(box.color.a, 0)                                                                           // hover: outline only
            mouseMove(win, 5, 5)
            var tab = find(m, function (c) { return c.tab === true && c.text === "Registry" })
            compare(tab.Accessible.role, Accessible.PageTab); compare(tab.Accessible.selected, true)
            var other = find(m, function (c) { return c.tab === true && c.text === "Settings" })
            compare(other.Accessible.selected, false)
            var scope = find(sp, function (c) { return c.values !== undefined && c.picked !== undefined })
            compare(scope.Accessible.role, Accessible.Grouping)
            var open = find(sp, function (c) { return c.row !== undefined && c.row.program === "p0" })
            verify(open.selected); verify(/, open$/.test(open.Accessible.name))
            var closed = find(sp, function (c) { return c.row !== undefined && c.row.program === "p2" })
            verify(!/open/.test(closed.Accessible.name))
        }
        // Refresh: a link in the count line, reachable by keyboard, calls the list with full:true; busy while it runs; a failure keeps the rows.
        function test_zzzzz_refresh() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            sp.clearAll(); wait(700)
            var btn = find(sp, function (c) { return c.text === "Refresh from the chain" })
            verify(btn); verify(btn.visible); verify(btn.activeFocusOnTab); compare(btn.Accessible.name, "Refresh the list from the chain")
            win.fullCalls = []; win.hold = true
            btn.forceActiveFocus(); keyClick(Qt.Key_Return)
            compare(win.fullCalls, ["listEntries"])
            verify(sp.loading); verify(sp.refreshing); compare(btn.text, "Refreshing"); verify(btn.activeFocus)   // busy state, focus kept
            keyClick(Qt.Key_Return); compare(win.fullCalls.length, 1)                                           // a second press while busy does nothing
            compare(sp.shown.length, 4)                                                                         // rows stay while it runs
            var held = win.held; win.hold = false
            held("error: sequencer unreachable: connection refused"); wait(50)
            verify(!sp.loading); compare(sp.shown.length, 4); verify(sp.refreshError.indexOf("unreachable") >= 0); compare(sp.error, "")
            compare(sp.refreshError.indexOf("error:"), -1)                                                      // the prefix is stripped
            compare(btn.text, "Refresh from the chain")
            keyClick(Qt.Key_Return); wait(50)                                                                   // retry: answered
            compare(win.fullCalls.length, 2); compare(sp.refreshError, ""); verify(!sp.loading)
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            inp.text = "tp"; wait(700); btn.forceActiveFocus(); keyClick(Qt.Key_Space); wait(50)
            compare(win.fullCalls[2], "searchEntries")                                                          // a search is refreshed with the same query
            sp.clearAll(); wait(700)
        }
        // Found in Basecamp 0.3.2: a chip that grew its cross moved the next chip from under the pointer; a new entry kept the old scroll
        // offset; a saved config left the list showing the old error or the old registry's rows.
        function test_zzzzzzz_basecamp_fixes() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            sp.clearAll(); wait(700)
            var chip = find(sp, function (c) { return c.text === "Deployer only" && c.toggled !== undefined })
            var w = chip.width; sp.deployerOnly = true; wait(20); compare(chip.width, w); sp.deployerOnly = false
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            var fl = find(ep, function (c) { return c.contentY !== undefined && c.contentHeight !== undefined })
            m.selected = "p1"; wait(100); fl.contentY = 200; m.selected = "p2"; wait(100); compare(fl.contentY, 0)
            var st = find(m, function (c) { return c.savedDraft !== undefined })
            var before = win.listCalls; st.save(); wait(100)
            compare(st.saved, "Saved"); verify(win.listCalls > before)
        }
        // The store home (Cards, the default): Tab reaches the search box, the chips, Refresh, the Cards | Table choice, then the cards; Enter opens a
        // card; a tag tile and "See all" show results as cards; Esc goes back to the home; the Table choice brings the rows back.
        function test_zzzzzzzz_home_cards() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            m.selected = ""; sp.selected = ""; sp.mode = "cards"; sp.clearAll(); wait(700)
            verify(sp.browsing)
            var home = find(sp, function (c) { return c.facts !== undefined && c.shelves !== undefined })
            verify(home.visible); compare(home.facts.programs, 4); compare(home.facts.entries, 4)
            compare(home.shelves[0].id, "recent")
            compare(find(sp, function (c) { return c.text === "With an interface" && c.toggled !== undefined }).on, false)   // the chip is named as the shelf is
            // Tab order after the Cards | Table choice: the first card, in reading order
            var choice = find(sp, function (c) { return c.values !== undefined && c.label === "Show as" })
            verify(choice.visible); compare(choice.current, "cards"); compare(choice.Accessible.name, "Show as")
            choice.forceActiveFocus(); keyClick(Qt.Key_Tab)
            var card = find(sp, function (c) { return c.group !== undefined && c.activeFocus })
            verify(card); compare(card.group.program, home.shelves[0].groups[0].program)
            // Enter opens the entry of that card (the same signal as a row: the program ID)
            var opened = []
            sp.opened.connect(function (p) { opened.push(p) })
            keyClick(Qt.Key_Return); compare(opened, [card.group.program])
            compare(m.selected, card.group.program); m.selected = ""; sp.selected = ""; wait(50)   // the entry replaced the list at this width: back to it
            // Down from the search box moves into the cards
            inp.forceActiveFocus(); keyClick(Qt.Key_Down)
            verify(find(sp, function (c) { return c.group !== undefined && c.activeFocus }) !== null)
            // A chip: results as cards; the count line says programs
            sp.idlOnly = true; wait(50)
            verify(!sp.browsing); compare(sp.groups.length, 3)
            var counts = find(sp, function (c) { return c.text === "3 of 4 programs" })
            verify(counts)
            sp.idlOnly = false; verify(sp.browsing)
            // A tag tile: p0..p3 carry no tags, so only "Other" exists; choosing it lists all four, and Esc goes back to the home
            var tile = find(sp, function (c) { return c.modelData !== undefined && c.modelData.tag === "other" && c.activeFocusOnTab === true })
            verify(tile); tile.forceActiveFocus(); keyClick(Qt.Key_Return)
            compare(sp.tileTag, "other"); verify(!sp.browsing); compare(sp.groups.length, 4); wait(50)
            verify(find(sp, function (c) { return c.text === "All shelves" && c.activeFocus }))   // focus moved to the way back
            keyClick(Qt.Key_Escape); compare(sp.tileTag, ""); verify(sp.browsing)
            // See all of a shelf
            sp.showShelf("recent"); verify(!sp.browsing); compare(sp.picked.title, "Recently registered")
            sp.clearAll()
            // Table: one row for each entry again, the same rows; the count line says entries
            choice.picked("table"); wait(100)
            compare(sp.mode, "table"); verify(!sp.browsing)
            verify(find(sp, function (c) { return c.text === "4 entries" }))
            verify(find(sp, function (c) { return c.row !== undefined && c.row.program === "p0" }).visible)
            choice.picked("cards"); wait(100); verify(sp.browsing)
        }
        // The detail page: tabs by keyboard, the two actions, the Versions sentence, the listing (plain text, links as text, fixed failure
        // sentences that never touch the plate), and collapsible sections under 560 px.
        function test_zzzzzzzzz_detail_page() {
            m.selected = ""; wait(50)
            win.listCid = "ok"; win.listAsks = []
            m.selected = "p0"; wait(600)
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            var plate = find(ep, function (c) { return c.objectName === "trustPlate" })
            compare(ep.tab, "overview"); verify(!ep.stacked)
            // Tabs: Left and Right open the next one (wrapping), Home and End the first and last
            var bar = find(ep, function (c) { return c.model !== undefined && c.current !== undefined && c.go !== undefined })
            verify(bar.visible); compare(bar.Accessible.role, Accessible.PageTabList)
            var t0 = find(bar, function (c) { return c.label === "Overview" })
            verify(t0.activeFocusOnTab); verify(t0.on); compare(t0.Accessible.role, Accessible.PageTab); verify(t0.Accessible.selected)
            t0.forceActiveFocus()
            keyClick(Qt.Key_Right); compare(ep.tab, "interface")
            keyClick(Qt.Key_End); compare(ep.tab, "registrations")
            keyClick(Qt.Key_Right); compare(ep.tab, "overview")   // wraps
            keyClick(Qt.Key_Left); compare(ep.tab, "registrations")
            keyClick(Qt.Key_Home); compare(ep.tab, "overview")
            // Overview: the listing text is plain text, the control and reordering characters are gone, the link is text and host and is copied, never opened
            var lb = find(ep, function (c) { return c.objectName === "listingBlock" })
            verify(lb.ok); compare(lb.said, "<b>bold</b> ab" + "c\nsecond")
            compare(win.listAsks, ["ok"])   // one getListing for the viewed entry
            var link = find(ep, function (c) { return c.objectName === "listingLink" })
            verify(link); compare(link.url, "https://example.org/docs")
            compare(find(link, function (c) { return c.what !== undefined && c.payload !== undefined }).payload, "https://example.org/docs")
            // Copy program ID: the one gold action; Enter copies; it confirms for 2 s
            var cp = find(ep, function (c) { return c.objectName === "copyProgramId" })
            verify(cp.primary); cp.forceActiveFocus(); keyClick(Qt.Key_Return); verify(cp.copied); compare(cp.text, "Copied")
            sink.text = ""; sink.paste(); compare(sink.text, "p0")
            // Verify here: the Source and build tab, with the exact command (nothing is run)
            find(ep, function (c) { return c.objectName === "verifyHere" }).triggered(); wait(50)
            compare(ep.tab, "source")
            compare(find(ep, function (c) { return c.objectName === "verifyBlock" }).command, "lez-registry verify p0")
            // Versions: the current version, said plainly, and that nothing earlier is kept
            ep.showTab("versions")
            var cv = find(ep, function (c) { return c.objectName === "currentVersion" })
            verify(cv.text.indexOf("Current version 1, registered 2025-10-09 08:53 UTC, revision\u00a03") === 0)
            verify(find(ep, function (c) { return c.text !== undefined && String(c.text).indexOf("keeps only the current version") >= 0 }))
            // The plate is the deployer's match whatever the listing says
            compare(plate.verdict, "match")
            // Registrations: the deployer first, then the others newest first, each with its own verdict
            ep.showTab("registrations"); wait(100)
            var rows = []
            var collect = function (it) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (c.objectName === "deployerRow" || c.objectName === "thirdPartyRow") rows.push(c); collect(c) } }
            collect(ep)
            compare(rows.length, 3); compare(rows[0].objectName, "deployerRow")
            compare(rows[0].verdict, "match"); compare(rows[1].verdict, "mismatch")   // Carol's own record, from localMark with her author
            verify(rows[1].modelData.author_label === "Carol" || rows[1].modelData.author_label === "Dave")
            // A listing that fails: one fixed sentence, no raw reason, the plate is untouched
            m.selected = ""; wait(50); win.listCid = "down"; m.selected = "p0"; wait(600)
            lb = find(ep, function (c) { return c.objectName === "listingBlock" })
            var fl = find(ep, function (c) { return c.objectName === "listingFailure" })
            verify(fl.visible); compare(fl.text, "The listing file is not available from storage now."); compare(lb.said, "")
            compare(plate.verdict, "match")
            // An icon that fails: the text stays, one fixed sentence
            m.selected = ""; wait(50); win.listCid = "iconbad"; m.selected = "p0"; wait(600)
            lb = find(ep, function (c) { return c.objectName === "listingBlock" })
            compare(lb.iconNote, "The icon is not shown: it is not a picture this version reads."); verify(lb.said !== "")
            // No listing: said once, plainly
            m.selected = ""; wait(50); win.listCid = ""; m.selected = "p0"; wait(600)
            verify(find(ep, function (c) { return c.text === "No listing. The author gave this entry no icon, text or links." }).visible)
            // Under 560 px the tabs are collapsible sections: Overview open, the rest closed; Enter opens one
            win.width = 500; wait(100)
            verify(ep.stacked); verify(!bar.visible)
            var heads = []
            var coll = function (it) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (c.objectName === "sectionHeader") heads.push(c); coll(c) } }
            coll(ep)
            compare(heads.length, 5)
            verify(/Overview, expanded$/.test(heads[0].Accessible.name)); verify(/Interface, collapsed$/.test(heads[1].Accessible.name))
            heads[1].forceActiveFocus(); keyClick(Qt.Key_Return)
            verify(/Interface, expanded$/.test(heads[1].Accessible.name)); compare(heads[1].Accessible.role, Accessible.Button)
            keyClick(Qt.Key_Space); verify(/Interface, collapsed$/.test(heads[1].Accessible.name))
            win.width = 700; wait(100)
            verify(!ep.stacked)
            m.selected = ""; wait(50)
        }
        // Store polish: the entry of a card has the whole width, so its facts column appears from a pane of 880 px (the table keeps its split, 60% pane);
        // Back puts the focus on the card that opened it; the five tabs are one Tab stop.
        function test_zzzzzzzzzza_facts_column_and_back() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            m.selected = ""; sp.mode = "cards"; sp.clearAll(); wait(700)
            var card = find(sp, function (c) { return c.group !== undefined && c.visible })
            var prog = card.group.program
            card.forceActiveFocus(); keyClick(Qt.Key_Return); wait(600)
            compare(m.selected, prog); verify(!sp.visible); verify(ep.showBack); compare(ep.width, win.width)   // the entry replaces the cards, which stay as they were
            var side = find(ep, function (c) { return c.factsW !== undefined }) // the body column
            win.width = 860; wait(100); verify(!ep.wide)
            win.width = 900; wait(100); verify(ep.wide); verify(find(ep, function (c) { return c.entry !== undefined && c.headerImmutable !== undefined }).visible)   // the facts column
            // the five tabs are one Tab stop: the open one. Right moves it; Tab leaves the bar; Shift+Tab comes back to the open tab
            var bar = find(ep, function (c) { return c.model !== undefined && c.current !== undefined && c.go !== undefined })
            var tabs = []
            var coll = function (it) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (c.label !== undefined && c.on !== undefined) tabs.push(c); coll(c) } }
            coll(bar)
            compare(tabs.length, 5)
            var stops = function () { return tabs.filter(function (t) { return t.activeFocusOnTab }).map(function (t) { return t.label }) }
            compare(stops(), ["Overview"])
            tabs[0].forceActiveFocus(); keyClick(Qt.Key_Right); compare(stops(), ["Interface"]); verify(tabs[1].activeFocus)
            keyClick(Qt.Key_Tab); verify(tabs.every(function (t) { return !t.activeFocus }))
            keyClick(Qt.Key_Backtab); verify(tabs[1].activeFocus)
            keyClick(Qt.Key_Left)
            // Back: the card that opened the entry has the focus again, and the page is where it was
            ep.back(); wait(100)
            verify(sp.visible); compare(m.selected, "")
            verify(card.activeFocus)
            // the table keeps list and entry side by side: the pane is 60% of the panel, so the facts column needs a 1467 px panel
            sp.mode = "table"; win.width = 1400; m.selected = "p0"; wait(600)
            verify(sp.visible); verify(!ep.showBack); compare(ep.width, 1400 - Math.round(1400 * 0.4) - 1); verify(!ep.wide)
            win.width = 1500; wait(100); verify(ep.wide)
            m.selected = ""; sp.mode = "cards"; win.width = 700; wait(100)
        }
        // Basecamp run: a tab picked below the fold kept the page where it was. A short tab used to shrink the page for a frame and throw it back to the top.
        function test_zzzzzzzzzzaa_tab_keeps_scroll() {
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            m.selected = ""; wait(50); win.listCid = ""; m.selected = "p0"; wait(600)
            var bar = find(ep, function (c) { return c.model !== undefined && c.current !== undefined && c.go !== undefined })
            var scroll = find(ep, function (c) { return c.contentY !== undefined && c.flicking !== undefined })
            var y = bar.mapToItem(scroll.contentItem, 0, 0).y - 40
            verify(y > 0); scroll.contentY = y; wait(50)
            var tab = find(bar, function (c) { return c.label === "Versions" })
            mouseClick(tab); wait(200)
            compare(ep.tab, "versions")
            compare(Math.round(bar.mapToItem(scroll, 0, 0).y), 40)   // the bar has not moved
            m.selected = ""; wait(50)
            // Basecamp run: Esc did nothing on an entry opened from a card (the card hid and took the focus with it)
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            sp.mode = "cards"; sp.clearAll(); wait(700)
            var card = find(sp, function (c) { return c.group !== undefined && c.visible })
            mouseClick(card); wait(600)
            compare(m.selected, card.group.program)
            keyClick(Qt.Key_Escape); wait(100)
            compare(m.selected, "")
        }
        // Basecamp run: a reordering character in an author label turned "<i>‮lebal</i>" into "<i></i>label". Every reply string is cleaned once.
        function test_zzzzzzzzzzab_reply_text_is_cleaned() {
            var r = m.decode(JSON.stringify({ entries: [{ author_label: "<i>‮lebal</i>", tags: ["⁦a⁩", "b\u0007"] }] }))
            compare(r.entries[0].author_label, "<i>lebal</i>"); compare(r.entries[0].tags, ["a", "b"])
            // a one-line field cannot draw a second line (a fake kind or verdict line); a description keeps its lines
            r = m.decode(JSON.stringify({ entry: { author_label: "Bob\nDeployer entry", version: "1\u2028Verified match", tags: ["x\ny"], description: "one\ntwo",
                build: { builder: "b\nc" } }, local_result: { commit: "c\r\nd" } }))
            compare(r.entry.author_label, "Bob Deployer entry"); compare(r.entry.version, "1 Verified match"); compare(r.entry.tags, ["x y"])
            compare(r.entry.description, "one\ntwo"); compare(r.entry.build.builder, "b c"); compare(r.local_result.commit, "c d")
            compare(m.decode("error: x"), "error: x")
            // Settings reads the file again on each visit (the CLI may have written it meanwhile)
            var n = win.configReads
            m.view = "settings"; wait(50); m.view = "registry"; m.view = "settings"; wait(50)
            compare(win.configReads, n + 2)
            m.view = "registry"
        }
        // Focus: a mouse press leaves no ring, a key press shows it; the item that was pressed and goes away hands the focus on, never drops it.
        function test_zzzzzzzzzzb_focus_ring_after_keys_only() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            m.selected = ""; sp.mode = "cards"; sp.clearAll(); wait(700)
            verify(sp.browsing)
            var store = find(sp, function (c) { return c.contentY !== undefined && c.contentWidth !== undefined })
            var tile = find(sp, function (c) { return c.modelData !== undefined && c.modelData.tag === "other" && c.activeFocusOnTab === true })
            store.contentY = Math.max(0, tile.mapToItem(store.contentItem, 0, 0).y - 100); wait(50)
            var pt = tile.mapToItem(win, tile.width / 2, tile.height / 2)
            mouseClick(win, pt.x, pt.y); wait(150)
            compare(sp.tileTag, "other")
            compare(m.tokens.keyNav, false)                                       // a pointer press: no ring
            var back = find(sp, function (c) { return c.text === "All shelves" })
            verify(back.activeFocus)                                              // but the focus is not lost: it sits on the way back
            verify(!find(back, function (c) { return c.objectName === "focusRing" }).visible)
            wait(300); keyClick(Qt.Key_Tab); compare(m.tokens.keyNav, true)       // a key press: the ring shows on whatever has the focus
            var held = sp.Window.window.activeFocusItem
            verify(held !== null)
            keyClick(Qt.Key_Backtab); verify(back.activeFocus)
            verify(find(back, function (c) { return c.objectName === "focusRing" }).visible)
            keyClick(Qt.Key_Return); wait(150)                                    // a key press on the link: the home, and a card holds the focus
            verify(sp.browsing)
            var held2 = find(sp, function (c) { return c.group !== undefined && c.activeFocus })
            verify(held2 !== null); verify(find(held2, function (c) { return c.objectName === "focusRing" }).visible)
            mouseClick(win, 5, 5); wait(50); compare(m.tokens.keyNav, false)
            verify(!find(held2, function (c) { return c.objectName === "focusRing" }).visible)
            wait(300); keyClick(Qt.Key_Tab)
        }
        // A search for words that only a claim holds: the card keeps the deployer entry as its face and says that another description matched.
        // The sort control is in both modes.
        function test_zzzzzzzzzzc_match_note_and_sort() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            m.selected = ""; sp.mode = "cards"; sp.sort = "newest"; sp.clearAll(); wait(700)
            var sort = find(sp, function (c) { return c.values !== undefined && c.label === "Sort by" })
            verify(!sort.visible)                                                  // the home prints a rule for each shelf instead
            inp.text = "tp"; wait(700)
            compare(sp.groups.length, 1)
            compare(sp.groups[0].face.kind, "deployer"); compare(sp.groups[0].face.name, "n0"); verify(sp.groups[0].matchOther)
            var card = find(sp, function (c) { return c.group !== undefined && c.visible })
            var note = find(card, function (c) { return c.objectName === "matchNote" })
            verify(note.visible); compare(note.text, "Match in another description")
            verify(/match in another description/.test(card.Accessible.name)); verify(!/claim/.test(card.Accessible.name))
            verify(sort.visible); compare(sort.Accessible.name, "Sort by"); compare(sort.current, "newest")
            sort.forceActiveFocus(); keyClick(Qt.Key_Right); compare(sp.sort, "name"); keyClick(Qt.Key_Left); compare(sp.sort, "newest")
            compare(find(sort, function (c) { return c.text === "Newest registered" }) !== null, true)
            compare(find(sort, function (c) { return c.text === "Name A to Z" }) !== null, true)
            sp.mode = "table"; verify(sort.visible)                                // the table has it too, with or without a query
            sp.clearAll(); wait(700); verify(sort.visible)
            sp.mode = "cards"; sp.sort = "newest"
        }
        // B8. Tab walks the home in reading order, and everything it reaches has a name a screen reader can say.
        function test_zzzzzzzzzzd_home_tab_order_and_names() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            m.selected = ""; sp.mode = "cards"; sp.clearAll(); wait(700)
            verify(sp.browsing)
            var w = sp.Window.window, seen = [], roles = []
            inp.forceActiveFocus()
            compare(inp.Accessible.name, "Search programs")
            for (var i = 0; i < 80; i++) {
                keyClick(Qt.Key_Tab)
                var it = w.activeFocusItem
                verify(it !== null)
                if (it === inp) break
                seen.push(it.Accessible.name); roles.push(it.Accessible.role)
                verify(it.Accessible.name !== "", "a focusable item with no accessible name, step " + i + ": " + it)
            }
            verify(i < 80, "Tab never came back to the search box: " + seen.join(" | "))
            // the order: scope, the chips, Refresh, the Cards | Table choice, Sort is not drawn on the home, then the cards in reading order
            compare(seen.slice(0, 5), ["Search in", "Deployer only", "With an interface", "Verified here", "Refresh the list from the chain"])
            compare(seen[5], "Show as")
            var home = find(sp, function (c) { return c.facts !== undefined && c.shelves !== undefined })
            var first = home.shelves[0].groups[0]
            verify(seen[6].indexOf(first.face.name + " " + first.face.version + " by ") === 0, "the first card is " + seen[6])
            verify(roles[6] === Accessible.Button)
            // a shelf's "See all" says what it opens; a tag tile says its tag and count
            verify(seen.some(function (n) { return /^See all \d+ programs under Recently registered$/.test(n) }), seen.join(" | "))
            verify(seen.some(function (n) { return /^Other, \d+ programs?$/.test(n) }), seen.join(" | "))
            // after the page: the header tabs (Registry, Settings, About), then the search box again
            compare(seen.slice(-3), ["Registry", "Settings", "About"])
            // groups: each shelf, the ledger, the tags
            var shelves = []
            var coll = function (it) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (c.shelf !== undefined && c.maxRows !== undefined) shelves.push(c); coll(c) } }
            coll(sp)
            verify(shelves.length >= 2)
            shelves.forEach(function (sh) { compare(sh.Accessible.role, Accessible.Grouping); verify(sh.Accessible.name.indexOf(sh.shelf.title + ", ") === 0) })
            compare(find(sp, function (c) { return c.Accessible.name === "What the registry holds" }).Accessible.role, Accessible.Grouping)
        }
        // B8. An empty registry, and a search or a filter that matches nothing: a plain sentence, one way out, and how a program gets here.
        function test_zzzzzzzzzzda_empty_states() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            var inp = find(sp, function (c) { return c.cursorPosition !== undefined && c.selectByMouse !== undefined })
            m.selected = ""; sp.mode = "cards"; sp.clearAll(); wait(700)
            var es = find(sp, function (c) { return c.actionText !== undefined && c.hint !== undefined })
            verify(!es.visible)
            inp.text = "zzz"; wait(700)
            verify(es.visible); compare(es.title, "No program matches"); compare(es.actionText, "Clear search"); verify(es.hint.indexOf("lez-registry register") >= 0)
            verify(es.line.indexOf("paste a program ID") >= 0); compare(es.command, "")
            verify(/^No program matches\./.test(es.Accessible.name))
            var act = find(es, function (c) { return c.text === "Clear search" })
            act.forceActiveFocus(); keyClick(Qt.Key_Return); wait(700)
            compare(sp.query, ""); verify(!es.visible); verify(sp.browsing)
            sp.deployerOnly = true; sp.idlOnly = true; sp.verifiedOnly = true; inp.text = "tp"; wait(700)   // a claim that is no deployer's: the chips leave nothing
            verify(es.visible); compare(es.title, "No program matches these filters"); compare(es.actionText, "Clear filters")
            sp.mode = "table"; compare(es.title, "No entry matches these filters")
            sp.clearAll(); sp.mode = "cards"; wait(700)
            // the registry holds nothing
            win.emptyList = true; sp.load(); wait(300)
            verify(es.visible); compare(es.title, "No programs registered yet"); compare(es.command, "lez-registry apply --author <your account> --dry-run")
            compare(es.actionText, "Refresh from the chain"); verify(es.hint !== "")
            sp.mode = "table"; compare(es.title, "No entries yet"); verify(es.command !== "")
            win.emptyList = false; sp.mode = "cards"
            win.fullCalls = []
            find(es, function (c) { return c.text === "Refresh from the chain" }).triggered(); wait(300)
            compare(win.fullCalls[0], "listEntries"); verify(!es.visible); compare(sp.shown.length, 4)
        }
        // B8. An older core with no getListing: marks only, no error anywhere, the plate untouched.
        function test_zzzzzzzzzzdc_old_core_no_listing() {
            var sp = find(m, function (c) { return c.deployerOnly !== undefined })
            win.noListing = true; win.listCid = "fresh"; win.listAsks = []   // a pointer the queue has not seen: nothing is kept for it
            m.selected = ""; sp.mode = "cards"; sp.clearAll(); wait(100)
            var ep = find(m, function (c) { return c.viewing !== undefined && c.showBack !== undefined })
            var loader = ep.icons
            m.selected = "p0"; wait(700)
            verify(loader.unsupported)                                     // the first answer switched the loader off for good
            var lb = find(ep, function (c) { return c.objectName === "listingBlock" })
            verify(!find(ep, function (c) { return c.objectName === "listingFailure" }).visible)   // not an error: one plain sentence
            verify(find(ep, function (c) { return c.text === "This entry names a listing. This version of the module does not read listings." }).visible)
            compare(find(ep, function (c) { return c.objectName === "trustPlate" }).verdict, "match")
            var asks = win.listAsks.length
            m.selected = ""; wait(100); sp.clearAll(); wait(700)
            compare(win.listAsks.length, asks)                             // nothing asked again
            win.noListing = false; win.listCid = ""
        }
    }
    TestCase {
        name: "errors"; when: windowShown
        Theme { id: thE }
        ErrorPanel { id: errPanel; parent: win; x: 3000; theme: thE; width: 600; height: 500 }   // off screen, but visible: the buttons are counted by what shows
        function find(it, ok) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (ok(c)) return c; var d = find(c, ok); if (d) return d } return null }
        // B8. Errors say the plain sentence first and the core's own text second; a layout newer than this module reads has no buttons, an older one has Settings.
        function test_error_kinds() {
            var mk = errPanel
            var kinds = { "error: sequencer unreachable: connection refused": ["unreachable", "Cannot reach the sequencer"], "error: no sequencer URL is set: x": ["no-url", "No sequencer URL is set"],
                "error: unsupported layout version 9": ["layout-new", "This module is too old for this registry"], "error: unsupported layout version 1": ["layout-old", "This registry is older than this module reads"],
                "error: <b>strange</b>": ["other", "The registry could not be read"] }
            for (var raw in kinds) {
                mk.layout = -1; mk.raw = raw
                compare(mk.kind, kinds[raw][0]); compare(mk.title, kinds[raw][1]); verify(mk.sentence !== ""); verify(mk.detail !== "")
                verify(mk.Accessible.name.indexOf(mk.title + ". ") === 0); compare(mk.Accessible.role, Accessible.AlertMessage)
            }
            mk.raw = "error: unsupported layout version 9"; compare(mk.canAct, false); compare(mk.detail, "layout 9, this module reads layout 2")
            mk.raw = "error: unsupported layout version 1"; compare(mk.canAct, true)
            var names = []
            var coll = function (it) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (c.text !== undefined && c.triggered !== undefined && c.visible) names.push(c.text); coll(c) } }
            coll(mk); compare(names, ["Open Settings"])            // older: Settings helps, Retry does not
            mk.raw = "error: sequencer unreachable"; names = []; coll(mk); compare(names, ["Retry", "Open Settings"])
            mk.raw = ""; mk.layout = 9; compare(mk.kind, "layout-new")   // the entry page passes the number
            mk.layout = 2; compare(mk.kind, "layout-old")                // not newer: it is a number the module does not read all the same
        }
    }
    // B8. Reduced motion: the seal settles once for a live match, and not for a cache answer, a failure or a host that asks for less motion.
    TestCase {
        name: "motion"; when: windowShown
        Theme { id: th }
        TrustSeal { id: live; theme: th; verdict: "match"; size: 56 }
        TrustSeal { id: filed; theme: th; verdict: "match"; neutral: true; size: 56 }
        TrustSeal { id: bad; theme: th; verdict: "mismatch"; size: 56 }
        Theme { id: thQ; reduceMotion: true }
        TrustSeal { id: quiet; theme: thQ; verdict: "match"; size: 56 }
        function test_motion() {
            verify(live.children[0].scale > 1.0)                           // mid-settle (the first frames of 260 ms)
            compare(quiet.children[0].scale, 1)
            compare(filed.children[0].scale, 1); compare(bad.children[0].scale, 1)
            wait(400)
            compare(live.children[0].scale, 1)
            compare(quiet.children[0].scale, 1)                             // a host that asks for less motion: no settle
            compare(thQ.motionSeal, 0); compare(thQ.motionFast, 0); compare(th.motionSeal, 260)
        }
    }
}
