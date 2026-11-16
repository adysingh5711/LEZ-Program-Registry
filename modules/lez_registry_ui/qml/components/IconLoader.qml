// The listing queue (ADR-29): turns the `listing_cid` of rows into author icons, one getListing call at a time.
// Rules, each a fact the tests pin:
//   - never a fetch in a list call: this object only calls getListing, and only when a card or page asks (`request`);
//   - a row with no `listing_cid` (or no hash) is never asked; an older core (`unknown method`) switches the loader off for good;
//   - one call in flight. Rows whose icon is already on this machine (`icon_cached`) go first, then the order of the asks;
//   - the answer is kept in memory by cid, so scrolling and a second page never ask twice. A bigger size (the detail page
//     asks for 128, a card for 64) is a new ask; a smaller one is served from what is kept;
//   - after two failures for one cid (`not-found` or `storage-unavailable`) it is never asked again. The first failure may be
//     asked once more. Every other answer (a mismatch, too large, invalid, none) is final;
//   - an icon failure keeps the text: the listing is stored with `icon: null`.
// Bind to `version` and read with `peek(cid)`: { status, reason, icon: {w,h,data}|null, icon_status, icon_reason, description,
// links, screenshots, cached }, or null when nothing is known yet.
import QtQuick
import "../Icons.js" as Icons

QtObject {
    id: il
    property var core: null              // function (method, args, done): Main.call
    readonly property int cardSize: 64   // the icon side a card asks for (core sizes: 32, 64, 128)
    readonly property int detailSize: 128
    property int version: 0              // +1 after every change
    property bool unsupported: false     // the core has no getListing
    readonly property bool busy: current !== null
    property var current: null
    property var queue: []
    property var kept: ({})              // cid -> { size, listing }
    property var fails: ({})             // cid -> count of storage failures

    function str(v) { return v === undefined || v === null ? "" : String(v) }

    function peek(cid) { var e = kept[cid]; return e ? e.listing : null }

    // Ask for the listing of `row` (its `listing_cid`, `listing_sha256`, `icon_cached`) at `size`.
    function request(row, size) {
        var cid = str(row && row.listing_cid), sha = str(row && row.listing_sha256)
        size = size || cardSize
        if (cid === "" || sha === "" || unsupported || typeof core !== "function") return
        if ((fails[cid] || 0) >= 2) return
        var e = kept[cid]
        if (e && e.size >= size && !Icons.isRetryable(e.listing.status)) return
        if (current && current.cid === cid && current.size >= size) return
        for (var i = 0; i < queue.length; i++) if (queue[i].cid === cid) { queue[i].size = Math.max(queue[i].size, size); return }
        queue.push({ cid: cid, sha: sha, size: size, cached: row.icon_cached === true })
        pump()
    }

    // The asker went away (a card scrolled out): a job that has not started is dropped.
    function release(cid) { queue = queue.filter(function (j) { return j.cid !== cid }) }

    function pump() {
        if (current !== null || unsupported || queue.length === 0) return
        var at = 0
        for (var i = 0; i < queue.length; i++) if (queue[i].cached) { at = i; break }
        var job = queue.splice(at, 1)[0], once = false
        current = job
        core("getListing", { cid: job.cid, sha256: job.sha, size: job.size }, function (reply) {
            if (once) return
            once = true
            il.finish(job, reply)
        })
    }

    function finish(job, reply) {
        var l = reply && typeof reply === "object" ? reply.listing : null
        if (!l || typeof l !== "object") {
            if (typeof reply === "string" && /unknown method|no such method|not implemented/i.test(reply)) { unsupported = true; queue = [] }
            l = { status: "storage-unavailable", reason: typeof reply === "string" ? reply : "" }   // an error from the bridge counts as storage not answering
        }
        var st = str(l.status)
        if (Icons.isRetryable(st)) fails[job.cid] = (fails[job.cid] || 0) + 1
        kept[job.cid] = { size: job.size, listing: {
            status: st, reason: str(l.reason), icon: Icons.decodeIcon(l), icon_status: str(l.icon_status), icon_reason: str(l.icon_reason),
            description: str(l.description), links: Array.isArray(l.links) ? l.links : [], screenshots: typeof l.screenshots === "number" ? l.screenshots : 0,
            cached: l.cached === true } }
        current = null
        version++
        Qt.callLater(pump)
    }
}
