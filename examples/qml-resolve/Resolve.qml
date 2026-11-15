// Shows what the LEZ program registry says about one program. Needs "lez_registry" in metadata.json "dependencies".
// Set `program` to a base58 program ID. Chain text is untrusted: every Text below is PlainText.
// The local verdict (docs/integrate.md, "Local verdict") is a fact about this machine. Only `match` looks verified.
import QtQuick

Item {
    id: root
    property string program: ""
    property var mock: null              // test hook: function (method, args, done). Null in the host.
    property var r: null                 // decoded reply, or an "error: ..." string
    readonly property bool failed: typeof r === "string"
    readonly property bool ok: !!r && !failed
    readonly property bool registered: ok && r.registered
    readonly property string freshText: !registered ? "" : r.freshness === "fresh" ? (typeof r.source === "object" ? "Current, local index " + r.source.cache_age_secs + " s old" : "Current, read live")
        : r.freshness === "stale" ? "Stale: the program changed after this entry was written"
        : r.freshness === "no-program" ? "Not a program" : "Freshness unknown"
    // label.verdict: one of six names. Missing = older core, use label.verified. Any other name = unverified, never match.
    readonly property string verdict: {
        if (!registered) return ""
        var v = r.label.verdict
        if (v === undefined || v === null) return r.label.verified ? "match" : "unverified"
        return ["match", "mismatch", "build-failed", "source-unavailable", "stale"].indexOf(v) >= 0 ? v : "unverified"
    }
    readonly property var verdictLines: ({
        "match": "Verified on this machine",
        "mismatch": "Rebuild does not match on this machine",
        "build-failed": "Rebuild failed on this machine",
        "source-unavailable": "Source not available on this machine",
        "stale": "Stale entry, not verified on this machine",
        "unverified": "Not verified on this machine" })
    readonly property var verdictDetails: ({
        "mismatch": "The rebuilt result differs from the entry.",
        "build-failed": "The rebuild did not finish here, so nothing is concluded about the program.",
        "source-unavailable": "Nothing is concluded about the program." })
    // The module's own sentence for the reason code. local_result.commit and .builder are chain text: not shown.
    readonly property string detail: {
        var lr = registered ? r.local_result : null
        if (lr && typeof lr.reason_text === "string" && lr.reason_text !== "") return lr.reason_text
        return verdictDetails[verdict] || ""
    }
    readonly property color verdictColor: verdict === "match" ? "#060" : (verdict === "mismatch" || verdict === "build-failed" || verdict === "source-unavailable") ? "#a00" : "#555"

    function decode(v) {                 // the bridge may hand back JSON text, once or twice encoded
        if (typeof v === "string" && v.indexOf("error:") === 0) return v
        try { v = JSON.parse(v) } catch (e) {}
        if (typeof v === "string" && v.indexOf("error:") !== 0) { try { v = JSON.parse(v) } catch (e) {} }
        return v
    }
    function resolve() {
        r = null
        if (program === "") return
        var args = { program: program }
        var done = function (raw) { r = decode(raw) }
        // qmllint disable unqualified
        if (mock) mock("resolveProgram", args, done)
        else if (typeof logos === "undefined" || !logos.callModule) r = "error: no logos bridge"
        else if (logos.callModuleAsync) logos.callModuleAsync("lez_registry", "resolveProgram", [JSON.stringify(args)], function (raw) { done(raw) })
        else done(logos.callModule("lez_registry", "resolveProgram", [JSON.stringify(args)]))
        // qmllint enable unqualified
    }
    onProgramChanged: resolve()
    Component.onCompleted: resolve()

    Column {
        width: parent.width; spacing: 6
        Text { visible: !root.r; text: "Reading the registry..."; textFormat: Text.PlainText }
        Text { visible: root.failed; text: root.failed ? root.r : ""; textFormat: Text.PlainText; color: "#a00"; width: parent.width; wrapMode: Text.Wrap }
        Text { visible: root.ok && !root.r.registered; text: "Not registered in the LEZ program registry"; textFormat: Text.PlainText; width: parent.width; wrapMode: Text.Wrap }
        Text { visible: root.registered; text: root.registered ? root.r.entry.name + " " + root.r.entry.version : ""; font.bold: true; textFormat: Text.PlainText; width: parent.width; wrapMode: Text.WrapAnywhere }
        Text { visible: root.registered; text: root.registered ? root.r.kind + ", " + root.freshText : ""; textFormat: Text.PlainText; width: parent.width; wrapMode: Text.Wrap }
        Text { visible: root.registered; text: root.registered ? root.verdictLines[root.verdict] : ""; color: root.verdictColor; font.bold: root.verdict !== "unverified" && root.verdict !== "stale"; textFormat: Text.PlainText; width: parent.width; wrapMode: Text.Wrap }
        Text { visible: root.registered && root.detail !== ""; text: root.detail; color: root.verdictColor; textFormat: Text.PlainText; width: parent.width; wrapMode: Text.Wrap }
        Text { visible: root.registered && root.r.idl.status !== "available"; text: root.registered ? "IDL unavailable (" + (root.r.idl.reason || "") + ")" : ""; textFormat: Text.PlainText; width: parent.width; wrapMode: Text.Wrap }
    }
}
