// A page for the program card and the shelf, until the store home uses them: it reads the mocked list, groups it with Store.js and
// draws shelves with an IconLoader on the same mock. scripts/ui-shots.qml loads it in its "cards" mode (360, 560 and 1000 px wide).
// Below the shelves a "Card states" block shows every face the card can draw: an author icon, a mark after each listing failure, an
// icon failure that keeps the text, a claim whose own icon is not used, no program on chain and a row with no verdict key.
import QtQuick
import "../modules/lez_registry_ui/qml"
import "../modules/lez_registry_ui/qml/components"
import "../modules/lez_registry_ui/qml/Store.js" as Store

Item {
    id: page
    property var mock: null
    property bool fromCache: false
    property var rows: []
    readonly property var groups: Store.group(rows)
    function pick(programs) { return programs.map(function (p) { return groups.filter(function (g) { return g.program === p })[0] }).filter(function (g) { return g }) }
    // the last state: a search matched another description of a program, not its face (Store.withFaces): one muted line says so
    function noted(g) { var o = {}; for (var k in g) o[k] = g[k]; o.matchOther = true; return o }
    readonly property var states: pick(["7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA", "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh", "claim-only", "gone", "v-match",
        "v-stale", "v-mismatch", "v-quantum", "v-oldcore"]).concat(pick(["v-stale", "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh"]).map(noted))
    readonly property var shelfList: Store.shelves(groups).filter(function (s) { return s.id === "recent" || s.id === "verified" })
    function focusFirst() { th.keyNav = true; var c = find(page, function (x) { return x.activeFocusOnTab === true && x.group !== undefined }); if (c) c.forceActiveFocus() }
    function find(it, ok) { for (var k = 0; k < it.children.length; k++) { var c = it.children[k]; if (ok(c)) return c; var d = find(c, ok); if (d) return d } return null }

    Theme { id: th }
    IconLoader { id: loader; core: function (m, a, d) { page.mock(m, a, d) } }
    Rectangle { anchors.fill: parent; color: th.page }
    Component.onCompleted: page.mock("listEntries", {}, function (r) {
        var base = r.entries, one = JSON.parse(JSON.stringify(base[0]))
        var claim = JSON.parse(JSON.stringify(one)); claim.program = "claim-only"; claim.kind = "third-party"; claim.name = "tally notes"; claim.author_label = "Carol"
        claim.listing_cid = "cid-tp"; claim.seq = 9; claim.verdict = "unverified"
        var gone = JSON.parse(JSON.stringify(one)); gone.program = "gone"; gone.name = "vault"; gone.author_label = "Gus"; gone.no_program = true; gone.listing_cid = ""; gone.verdict = "unverified"
        var bare = JSON.parse(JSON.stringify(one)); bare.program = "v-oldcore"; bare.name = "ledger old"; bare.author_label = "Hal"; bare.listing_cid = ""; delete bare.verdict
        page.rows = base.concat([claim, gone, bare])
    })

    Column {
        x: th.s5; y: th.s5
        width: page.width - 2 * th.s5
        spacing: th.s6
        Repeater {
            model: page.shelfList
            Shelf {
                required property var modelData
                theme: th; shelf: modelData; icons: loader; fromCache: page.fromCache; width: parent.width
            }
        }
        Shelf {
            theme: th; icons: loader; fromCache: page.fromCache; width: parent.width; maxRows: 4
            shelf: ({ id: "states", title: "Card states", rule: "Every face the card can draw", groups: page.states, count: page.states.length })
        }
    }
}
