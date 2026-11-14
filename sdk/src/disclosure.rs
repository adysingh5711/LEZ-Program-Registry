//! Every optional network use besides the user's own sequencer, and the switch that turns it off.
//! The SDK and CLI send no telemetry or analytics; this list is what `lez-registry about` prints.

/// `(what is contacted and why, switch that avoids it)`.
pub const DISCLOSURES: &[(&str, &str)] = &[
    (
        "Git forge: clones the source repository to rebuild and verify a program.",
        "--no-git",
    ),
    (
        "crates.io: downloads Rust dependencies during a verification build.",
        "--offline",
    ),
    (
        "Builder image registry: pulls the pinned builder container image.",
        "--builder-local",
    ),
];

/// Print the one line every optional network use owes the user, before the call is made.
pub fn announce(host: &str, reason: &str, switch: &str) {
    eprintln!("network: contacting {host} for {reason} (disable with {switch})");
}

/// Host part of a git remote (`https://h/p`, `ssh://u@h:22/p`, `u@h:p`); empty for a local path.
pub fn host_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |x| x.1);
    let auth = rest.split('/').next().unwrap_or("");
    let host = auth.rsplit('@').next().unwrap_or("");
    if rest.len() == url.len() && !auth.contains(':') && !auth.contains('@') {
        return ""; // a bare relative path, not a remote
    }
    host.split(':').next().unwrap_or("")
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_of_remotes() {
        for (u, h) in [
            ("https://github.com/o/r.git", "github.com"),
            ("ssh://git@host.example:22/o/r", "host.example"),
            ("git@gitlab.com:o/r.git", "gitlab.com"),
            ("/tmp/repo", ""),
            ("file:///tmp/repo", ""),
            ("repo", ""),
        ] {
            assert_eq!(super::host_of(u), h, "{u}");
        }
    }

    #[test]
    fn offline_disclosures_name_their_switches() {
        let switches: Vec<_> = super::DISCLOSURES.iter().map(|d| d.1).collect();
        assert_eq!(switches, ["--no-git", "--offline", "--builder-local"]);
    }
}
