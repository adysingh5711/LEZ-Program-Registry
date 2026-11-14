//! Every optional network use besides the user's own sequencer, and the switch that turns it off.
//! The SDK and CLI send no telemetry or analytics; this list is what `lez-registry about` prints.

/// `(what is contacted and why, switch that avoids it)`.
pub const DISCLOSURES: &[(&str, &str)] = &[
    ("Git forge: clones the source repository to rebuild and verify a program.", "--no-git"),
    ("crates.io: downloads Rust dependencies during a verification build.", "--offline"),
    ("Builder image registry: pulls the pinned builder container image.", "--builder-local"),
];

#[cfg(test)]
mod tests {
    #[test]
    fn offline_disclosures_name_their_switches() {
        let switches: Vec<_> = super::DISCLOSURES.iter().map(|d| d.1).collect();
        assert_eq!(switches, ["--no-git", "--offline", "--builder-local"]);
    }
}
