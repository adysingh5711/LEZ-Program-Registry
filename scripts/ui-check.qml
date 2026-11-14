// Loads the UI view against a mocked core (Main.qml's `mock` hook), drives both pages and renders PNGs.
//   scripts/ui-check.sh [out dir]
import QtQuick

Item {
    id: win
    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    width: Number(args[1])
    height: 800
    property string out: args[2]
    property string tag: args[3]

    readonly property string pA: "7Xb9kQe2mWvRt4Yp8LdN3sHcZu5JfGaVxTq6BkMr1ZkA"
    readonly property string pB: "3RcDf8LmQw2YtHn6VxKp9ZsBe4JaGuTq5MrNb7WkXvEh"
    function entry(kind, program, name, label) {
        return { kind: kind, program: program, author: "9QmZx3LdKe7RtVw2YpHn5BsJcUf4GaXq8TrNk6MbWvEs", name: name, version: "1.2.0",
            author_label: label, description: "Counts things on LEZ. Mock data for the layout check, long enough to wrap across the measure of the detail pane so that the line height and the column width can be judged.",
            tags: ["counter", "example"], image_id: "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12",
            idl_cid: "zDvZRwzmCounterIdlCid", idl_sha256: "00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff",
            source_url: "https://example.org/lez/counter", source_commit: "0123456789abcdef0123456789abcdef01234567", source_cid: null, source_sha256: null,
            build: { builder: "risczero/risc0-guest-builder:r0.1.88", manifest_path: "program/Cargo.toml", bin: "counter", features: "", locked: true },
            registered_at_ms: 1760000000000, updated_at_ms: 1761000000000, revision: 3, seq: 4 }
    }
    function mock(method, args, done) {
        if (method === "listEntries" || method === "searchEntries") {
            var es = [entry("deployer", pA, "counter", "Alice"), entry("deployer", pB, "guestbook with a long program name", "Bob Labs"), entry("third-party", pB, "guestbook notes", "Carol")]
            es[2].no_program = false
            if (args.name === "zzz") es = []
            if (args.name === "boom") { done("error: sequencer unreachable: connection refused"); return }
            done({ source: { cache_age_secs: 42 }, count: es.length, entries: es })
        } else if (method === "resolveProgram") {
            if (args.program === "nothing") { done({ registered: false, entry: null, kind: null, freshness: "no-program", third_party_count: 0, header_immutable: false, unsupported_layout: null, idl: { status: "not-configured" }, source: "live", label: { text: "x", kind: "unregistered", freshness: "no-program", verified: false } }); return }
            var e = entry("deployer", args.program, "counter", "Alice")
            done({ registered: true, entry: e, kind: "deployer", freshness: "fresh", third_party_count: 1, header_immutable: false, unsupported_layout: null,
                idl: { status: "unresolvable", reason: "storage down" }, source: "live", label: { text: "counter", kind: "deployer", freshness: "fresh", verified: true } })
        } else if (method === "thirdPartyEntries")
            done({ count: 1, entries: [entry("third-party", args.program, "counter notes", "Carol")] })
        else done("error: mock has no " + method)
    }

    property Item view   // created with `mock` as an initial property, so the first load already uses it
    Component.onCompleted: {
        var c = Qt.createComponent(args[0])
        if (c.status !== Component.Ready) { console.warn(c.errorString()); Qt.quit(); return }
        view = c.createObject(win, { mock: win.mock, width: win.width, height: win.height })
        step1.start()
    }
    property int step: 0
    function shot(name, then) {
        view.grabToImage(function (r) { r.saveToFile(out + "/" + tag + "-" + name + ".png"); then() })
    }
    Timer { id: step1; interval: 600; onTriggered: win.shot("1-list", function () { view.selected = win.pA; step2.start() }) }
    Timer { id: step2; interval: 600; onTriggered: win.shot("2-entry", function () { view.selected = "nothing"; step3.start() }) }
    Timer { id: step3; interval: 600; onTriggered: win.shot("3-unregistered", function () { Qt.quit() }) }
}
