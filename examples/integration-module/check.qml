// Offscreen check for qml/Main.qml with a mocked core. Run by scripts/ui-shots.sh. Args after "--": out dir.
// Types a program ID, presses Enter, and checks that the registry's answer is on screen.
import QtQuick
import "qml"

Item {
    id: win
    width: 360; height: 400
    readonly property string out: Qt.application.arguments[Qt.application.arguments.indexOf("--") + 1]
    function mock(method, args, done) {
        done(method === "resolveProgram" && args.program === "demo"
             ? JSON.stringify({ registered: true, entry: { name: "demo", version: "1.0.0" }, kind: "deployer", freshness: "fresh",
                                source: "live", idl: { status: "unresolvable", reason: "no storage node" }, label: { verified: false } })
             : "error: unexpected call " + method)
    }
    Main { id: main; anchors.fill: parent; mock: win.mock }
    function find(it, pred) {
        for (var k = 0; k < it.children.length; k++) {
            var c = it.children[k]
            if (pred(c)) return c
            var f = find(c, pred)
            if (f) return f
        }
        return null
    }
    function seen(s) { return find(main, function (c) { return c.textFormat !== undefined && c.visible && c.text.indexOf(s) >= 0 }) !== null }
    Timer { interval: 400; running: true; onTriggered: {
        var input = win.find(main, function (c) { return c.selectByMouse !== undefined })
        input.text = " demo "
        input.accepted()
        var ok = win.seen("demo 1.0.0") && win.seen("deployer, Current, read live") && win.seen("IDL unavailable (no storage node)")
        console.log(ok ? "integration module: ok" : "integration module: FAIL")
        win.grabToImage(function (r) { r.saveToFile(win.out + "/integration-module.png"); Qt.exit(ok ? 0 : 1) })
    } }
}
