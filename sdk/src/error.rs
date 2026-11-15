//! One error type for every SDK call (P2-09), and short reasons for refused transactions.

use crate::chain::ChainError;
use registry_core::DecodeError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SdkError {
    /// The sequencer could not be reached or answered with an error.
    Rpc(String),
    /// A stored record does not parse, or is not the kind expected.
    Decode(String),
    /// A record written with a layout this client does not read (older or newer).
    UnsupportedLayout(u8),
    Storage(String),
    /// The registry program refused a transaction. Holds the short reason.
    Tx(String),
    Config(String),
    /// A container build or image id computation failed.
    Build(String),
    /// A write was asked for with no node to send it to.
    Offline,
}

impl std::fmt::Display for SdkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rpc(e) => write!(f, "network: {e}"),
            Self::Decode(e) => write!(f, "cannot read record: {e}"),
            Self::UnsupportedLayout(n) if *n > registry_core::LAYOUT => {
                write!(f, "{}: update it", layout_reason(*n))
            }
            Self::UnsupportedLayout(n) => f.write_str(&layout_reason(*n)),
            Self::Storage(e) => write!(f, "storage: {e}"),
            Self::Tx(e) => write!(f, "refused: {e}"),
            Self::Config(e) => write!(f, "config: {e}"),
            Self::Build(e) => write!(f, "build: {e}"),
            Self::Offline => f.write_str("offline: no sequencer to send to"),
        }
    }
}
impl std::error::Error for SdkError {}

impl From<ChainError> for SdkError {
    fn from(e: ChainError) -> Self {
        Self::Rpc(e.0)
    }
}
impl From<DecodeError> for SdkError {
    fn from(e: DecodeError) -> Self {
        match e {
            DecodeError::UnsupportedLayout(n) => Self::UnsupportedLayout(n),
            e => Self::Decode(e.to_string()),
        }
    }
}

/// Why a record of layout `n` is not read: it is older or newer than this client's layout.
pub fn layout_reason(n: u8) -> String {
    let age = if n < registry_core::LAYOUT {
        "older"
    } else {
        "newer"
    };
    format!("record layout {n} is {age} than this client")
}

/// One-line reason for a guest panic text (the `RegError` name is its prefix).
pub fn tx_reason(panic_text: &str) -> &'static str {
    const REASONS: [(&str, &str); 11] = [
        (
            "NestedCall",
            "send registry messages directly, not from another program",
        ),
        ("ForgedInternal", "internal message from the wrong sender"),
        ("Unauthorized", "you do not control this program"),
        ("NotAuthor", "only the entry's author can apply this"),
        ("NotFound", "no entry to update"),
        ("SlotTaken", "this program already has a registered entry"),
        ("BadTarget", "message sent to the wrong account"),
        (
            "BadName",
            "name must be lowercase ASCII letters, digits, '-' or '_'",
        ),
        ("FieldTooLong", "a field is over its length limit"),
        ("FieldEmpty", "a required field is empty"),
        ("BadState", "the stored record is unreadable"),
    ];
    REASONS
        .iter()
        .find(|(name, _)| panic_text.contains(name))
        .map_or("the registry refused the transaction", |(_, r)| r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_conversions() {
        assert_eq!(
            SdkError::from(ChainError("x".into())),
            SdkError::Rpc("x".into())
        );
        assert_eq!(
            SdkError::from(DecodeError::UnsupportedLayout(9)),
            SdkError::UnsupportedLayout(9)
        );
        assert!(matches!(
            SdkError::from(DecodeError::Empty),
            SdkError::Decode(_)
        ));
        assert!(
            SdkError::UnsupportedLayout(9)
                .to_string()
                .contains("update")
        );
    }

    #[test]
    fn layout_reason_says_older_or_newer() {
        let (old, new) = (registry_core::LAYOUT - 1, registry_core::LAYOUT + 1);
        assert!(layout_reason(old).contains("older"));
        assert!(layout_reason(new).contains("newer"));
        assert!(
            !SdkError::UnsupportedLayout(old)
                .to_string()
                .contains("update")
        );
        assert!(
            SdkError::UnsupportedLayout(new)
                .to_string()
                .contains("newer")
        );
    }

    #[test]
    fn error_tx_reason_maps_guest_panics() {
        for name in [
            "Unauthorized",
            "SlotTaken",
            "NotAuthor",
            "FieldTooLong(\"name\")",
            "ForgedInternal",
        ] {
            let r = tx_reason(&format!("guest panicked: {name}"));
            assert_ne!(r, tx_reason("something else"), "{name}");
        }
        assert!(
            tx_reason("NestedCall: registry messages are accepted at the transaction root only")
                .contains("directly")
        );
        assert_eq!(tx_reason("boom"), "the registry refused the transaction");
    }
}
