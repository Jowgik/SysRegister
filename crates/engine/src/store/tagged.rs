//! Whether a row's tag is its own.

/// Whether a row's tag is the tag of its row under its wall's key (design.md E4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tagged {
    /// The tag is its row's.
    Holds,
    /// The tag is absent or another row's.
    Fails,
}
