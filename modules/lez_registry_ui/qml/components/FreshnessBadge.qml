// Renders the core's `freshness` field as a word and a mark. The UI never recomputes it.
// `source` is the reply's `source`: "live" or { cache_age_secs }.
import QtQuick

Badge {
    id: f
    property string freshness: "unknown"
    property var source: "live"
    function age(s) { return s < 90 ? s + " s" : s < 5400 ? Math.round(s / 60) + " min" : Math.round(s / 3600) + " h" }
    readonly property bool cached: source !== null && typeof source === "object"
    label: freshness === "fresh" ? (cached ? "Current, local index " + age(source.cache_age_secs) + " old" : "Current, read live")
         : freshness === "stale" ? "Stale"
         : freshness === "no-program" ? "Not a program"
         : "Freshness unknown"
    variant: freshness === "fresh" ? "solid" : freshness === "stale" ? "half" : "dash"
    tone: freshness === "fresh" ? theme.textMuted : freshness === "stale" ? theme.caution : theme.info
    wash: freshness === "fresh" ? Qt.alpha(theme.textMuted, 0.14) : freshness === "stale" ? theme.cautionWash : theme.infoWash
}
