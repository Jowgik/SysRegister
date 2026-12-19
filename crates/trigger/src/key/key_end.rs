//! When a key stops being valid.

/// When a key stops being valid: stated either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyEnd {
    /// The key has not ended.
    Open,
    /// The key is valid until this time, which is the first time it is not.
    Ended(i64),
}
