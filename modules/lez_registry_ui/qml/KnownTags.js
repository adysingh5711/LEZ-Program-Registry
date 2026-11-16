// The shipped known-tags map (store model, ADR-30): seven canonical tags and one derived bucket, "Other".
// Authors write free tags; a tag is folded (lower-case, trimmed, "_" and spaces to "-") and looked up here. A tag that
// is not listed stays searchable but belongs to no tile. Fixed order: it is the order of the tiles. Read-only in the UI.
.pragma library

var tiles = [
    { tag: "token", title: "Token", aliases: ["tokens", "erc20", "fungible-token", "ft"] },
    { tag: "defi", title: "DeFi", aliases: ["amm", "swap", "dex", "lending"] },
    { tag: "governance", title: "Governance", aliases: ["dao", "voting", "multisig"] },
    { tag: "identity", title: "Identity", aliases: ["names", "naming", "did"] },
    { tag: "wallet", title: "Wallet and accounts", aliases: ["wallets", "account", "accounts"] },
    { tag: "infrastructure", title: "Infrastructure and tools", aliases: ["infra", "tooling", "tools", "registry", "oracle", "bridge"] },
    { tag: "example", title: "Examples", aliases: ["examples", "demo", "tutorial", "test"] }
]
var other = { tag: "other", title: "Other", aliases: [] }   // derived: every face with no known tag. Not a tag an author can write.

function norm(t) { return String(t === undefined || t === null ? "" : t).trim().toLowerCase().replace(/[_\s]+/g, "-") }

// canonical tag of one free tag, or "" when it is not in the map
function fold(t) {
    var n = norm(t)
    for (var i = 0; i < tiles.length; i++) if (tiles[i].tag === n || tiles[i].aliases.indexOf(n) >= 0) return tiles[i].tag
    return ""
}

// the canonical tags of a tag list, in tile order, each once. [] when none is known.
function known(tags) {
    var seen = {}
    ;(Array.isArray(tags) ? tags : []).forEach(function (t) { var c = fold(t); if (c) seen[c] = true })
    return tiles.map(function (t) { return t.tag }).filter(function (c) { return seen[c] })
}
