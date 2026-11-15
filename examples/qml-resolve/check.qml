// Offscreen check for Resolve.qml with a mocked core. Run by scripts/ui-shots.sh. Args after "--": out dir.
// Renders one column per state, checks the visible text of each, and quits non-zero on a mismatch.
import QtQuick

Item {
    id: win
    width: 1200; height: 500
    readonly property string out: Qt.application.arguments[Qt.application.arguments.indexOf("--") + 1]
    readonly property var entry: ({ name: "<b>counter</b>", version: "1.0.0" })
    readonly property string hex: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    // Shapes as in docs/integrate.md: label.verdict and local_result (nine keys, null when not applicable).
    function lres(verdict, rebuilt, reason, reasonText) {
        return { verdict: verdict, at_ms: 1763200300000, image_id: hex, commit: "<b>evil</b> commit", builder: "<i>evil</i> builder",
                 rebuilt_image_id: rebuilt ? hex : null, elf: false, reason: reason, reason_text: reasonText }
    }
    function reply(fresh, source, idl, verdict, verified, local, registered) {
        var label = { text: "counter 1.0.0", kind: "deployer", freshness: fresh, verified: verified }
        if (verdict !== undefined) label.verdict = verdict          // undefined = an old core, no field
        return { registered: registered, entry: registered ? entry : null, kind: registered ? "deployer" : null, freshness: fresh,
                 source: source, idl: idl, label: label, local_result: local === undefined ? null : local }
    }
    readonly property var idlOk: ({ status: "available", idl: {} })
    readonly property var replies: ({
        "fresh": reply("fresh", "live", idlOk, "match", true, lres("match", true, null, null), true),
        "cached": reply("fresh", { cache_age_secs: 7300 }, { status: "hash-mismatch", reason: "content does not match the on-chain SHA-256" }, "unverified", false, null, true),
        "stale": reply("stale", "live", { status: "unresolvable", reason: "storage node has no such content" }, "stale", false, null, true),
        "mismatch": reply("fresh", "live", idlOk, "mismatch", false, lres("mismatch", true, "image-id-differs", "The rebuilt image ID differs from the one on chain."), true),
        "buildfailed": reply("fresh", "live", idlOk, "build-failed", false, lres("build-failed", false, null, null), true),
        "nosource": reply("fresh", "live", idlOk, "source-unavailable", false, lres("source-unavailable", false, "no-storage-node", "No storage node is set up, so the source archive was not fetched."), true),
        "unverified": reply("fresh", "live", idlOk, "unverified", false, null, true),
        "oldyes": reply("fresh", "live", idlOk, undefined, true, undefined, true),
        "oldno": reply("fresh", "live", idlOk, undefined, false, undefined, true),
        "unknown": reply("fresh", "live", idlOk, "<b>verified</b>", true, null, true),
        "none": reply("no-program", "live", { status: "not-configured" }, "unverified", false, null, false)
    })
    function mock(method, args, done) {
        var p = args.program
        if (method !== "resolveProgram") { done("error: mock has no " + method); return }
        if (p === "cached") done(JSON.stringify(JSON.stringify(replies[p])))
        else if (p === "fresh") done(JSON.stringify(replies[p]))
        else if (p === "down") done("error: sequencer unreachable: connection refused")
        else done(replies[p])
    }
    readonly property var notVerified: ["Verified", "Rebuild", "Source not", "Stale entry"]
    readonly property var cases: [
        ["fresh",  ["<b>counter</b> 1.0.0", "deployer, Current, read live", "Verified on this machine"], ["IDL unavailable", "Not verified", "Rebuild", "evil"]],
        ["cached", ["deployer, Current, local index 7300 s old", "IDL unavailable (content does not match the on-chain SHA-256)", "Not verified on this machine"], notVerified],
        ["stale",  ["deployer, Stale", "Stale entry, not verified on this machine", "IDL unavailable (storage node has no such content)"], ["Verified", "Rebuild", "Source not"]],
        ["none",   ["Not registered in the LEZ program registry"], ["IDL", "Verified", "Not verified"]],
        ["down",   ["error: sequencer unreachable: connection refused"], ["Not registered", "Verified", "Not verified"]],
        ["mismatch", ["Rebuild does not match on this machine", "The rebuilt image ID differs from the one on chain."], ["Verified", "Not verified", "evil", "image-id-differs"]],
        ["buildfailed", ["Rebuild failed on this machine", "The rebuild did not finish here, so nothing is concluded about the program."], ["Verified", "Not verified", "evil"]],
        ["nosource", ["Source not available on this machine", "No storage node is set up, so the source archive was not fetched."], ["Verified", "Not verified", "evil", "no-storage-node"]],
        ["unverified", ["Not verified on this machine"], notVerified],
        ["oldyes", ["Verified on this machine"], ["Not verified", "Rebuild", "Source not"]],
        ["oldno", ["Not verified on this machine"], notVerified],
        ["unknown", ["Not verified on this machine"], ["Verified on", "Rebuild", "Source not", "<b>verified</b>"]]
    ]
    Grid {
        id: row
        columns: 6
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
