// Offscreen check for Resolve.qml with a mocked core. Run by scripts/ui-shots.sh. Args after "--": out dir.
// Renders one column per state, checks the visible text of each, and quits non-zero on a mismatch.
import QtQuick

Item {
    id: win
    width: 1000; height: 260
    readonly property string out: Qt.application.arguments[Qt.application.arguments.indexOf("--") + 1]
    readonly property var entry: ({ name: "<b>counter</b>", version: "1.0.0" })
    function reply(fresh, source, idl, verified, registered) {
        return { registered: registered, entry: registered ? entry : null, kind: registered ? "deployer" : null, freshness: fresh,
                 source: source, idl: idl, label: { verified: verified } }
    }
    function mock(method, args, done) {
        var p = args.program
        if (method !== "resolveProgram") { done("error: mock has no " + method); return }
        if (p === "fresh") done(JSON.stringify(reply("fresh", "live", { status: "available", idl: {} }, true, true)))
        else if (p === "cached") done(JSON.stringify(JSON.stringify(reply("fresh", { cache_age_secs: 7300 }, { status: "hash-mismatch", reason: "content does not match the on-chain SHA-256" }, false, true))))
        else if (p === "stale") done(reply("stale", "live", { status: "unresolvable", reason: "storage node has no such content" }, false, true))
        else if (p === "none") done(reply("no-program", "live", { status: "not-configured" }, false, false))
        else if (p === "down") done("error: sequencer unreachable: connection refused")
    }
    readonly property var cases: [
        ["fresh",  ["<b>counter</b> 1.0.0", "deployer, Current, read live", "Verified on this machine"], ["IDL unavailable"]],
        ["cached", ["deployer, Current, local index 7300 s old", "IDL unavailable (content does not match the on-chain SHA-256)"], ["Verified"]],
        ["stale",  ["deployer, Stale", "IDL unavailable (storage node has no such content)"], ["Verified"]],
        ["none",   ["Not registered in the LEZ program registry"], ["IDL", "Verified"]],
        ["down",   ["error: sequencer unreachable: connection refused"], ["Not registered"]]
    ]
    Row {
        id: row
        spacing: 12
        Repeater {
            model: win.cases
            Resolve { width: 190; height: 240; program: modelData[0]; mock: win.mock }
        }
    }
    function texts(it, acc) {
        for (var k = 0; k < it.children.length; k++) {
            var c = it.children[k]
            if (c.textFormat !== undefined && c.visible) { if (c.textFormat !== Text.PlainText) acc.bad = true; acc.list.push(c.text) }
            texts(c, acc)
        }
        return acc
    }
    Timer { interval: 600; running: true; onTriggered: {
        var failed = 0
        for (var i = 0; i < win.cases.length; i++) {
            var acc = win.texts(row.children[i], { list: [], bad: false })
            var all = acc.list.join("\n")
            if (acc.bad) { console.warn("FAIL " + win.cases[i][0] + ": a visible Text is not PlainText"); failed++ }
            win.cases[i][1].forEach(function (s) { if (all.indexOf(s) < 0) { console.warn("FAIL " + win.cases[i][0] + ": missing '" + s + "' in: " + all); failed++ } })
            win.cases[i][2].forEach(function (s) { if (all.indexOf(s) >= 0) { console.warn("FAIL " + win.cases[i][0] + ": unexpected '" + s + "' in: " + all); failed++ } })
        }
        console.log(failed === 0 ? "resolve sample: all states ok" : "resolve sample: " + failed + " failures")
        win.grabToImage(function (r) { r.saveToFile(win.out + "/resolve-sample.png"); Qt.exit(failed === 0 ? 0 : 1) })
    } }
}
