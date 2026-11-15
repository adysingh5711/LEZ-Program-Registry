// Keyboard check of the search page (scripts/ui-shots.sh runs it with qmltestrunner): Tab order, scope arrows, chips, "/" and Esc.
import QtQuick
import QtTest
import "../modules/lez_registry_ui/qml"

Item {
    id: win
    width: 700; height: 800
    function mock(method, args, done) {
        if (method === "getConfig") { done({ config: { sequencer_url: "http://x", storage_ctl: null, storage_ctl_dir: null, registry_id: "r", allow_git: false, allow_crates_io: true, allow_image_pull: false, trusted_publishers: [] }, config_path: "/x" }); return }
        if (method !== "listEntries" && method !== "searchEntries") { done("error: no"); return }
        var es = []
        for (var i = 0; i < 4; i++) es.push({ kind: i === 3 ? "third-party" : "deployer", program: "p" + i, author: "a", name: "n" + i, version: "1", author_label: "A", idl_cid: i === 1 ? "" : "x", verdict: i === 0 ? "match" : "unverified" })
        done({ source: "live", count: 4, entries: es })
    }
    Main { id: m; anchors.fill: parent; mock: win.mock }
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
    }
}
