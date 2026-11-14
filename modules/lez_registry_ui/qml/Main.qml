// LEZ Program Registry view. QML-only: every call to the Core Module goes through call() below.
// Skeleton: the screens come with P4-06.
import QtQuick

Item {
    id: root

    // The ONE place that talks to lez_registry (ADR-14). Args are one JSON object as text.
    // Async so a slow core call never freezes the UI; a host without callModuleAsync gets the blocking call.
    // `done(reply)` runs once: the decoded JSON value, or an "error: ..." string.
    function call(method, args, done) {
        // qmllint disable unqualified
        // `logos` is injected by the C++ host at runtime; it has no static QML type.
        var wire = [JSON.stringify(args || {})]
        if (typeof logos === "undefined" || !logos.callModule)
            done("error: no logos bridge (run inside Basecamp or logos-standalone-app)")
        else if (logos.callModuleAsync)
            logos.callModuleAsync("lez_registry", method, wire, function (raw) { done(decode(raw)) })
        else
            done(decode(logos.callModule("lez_registry", method, wire)))
        // qmllint enable unqualified
    }
    // Replies are JSON text, sometimes double-encoded by the bridge. Core errors start with "error: ".
    function decode(v) {
        if (typeof v === "string" && v.indexOf("error:") === 0) return v
        try { v = JSON.parse(v) } catch (e) {}
        if (typeof v === "string") { try { v = JSON.parse(v) } catch (e) {} }
        if (v && typeof v.error === "string") return "error: " + v.error + (v.message ? ": " + v.message : "")
        return v
    }

    Text {
        anchors.centerIn: parent
        text: "Program Registry"
        font.pixelSize: 24
    }
}
