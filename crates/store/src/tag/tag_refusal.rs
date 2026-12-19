//! Why a tag was not made or did not hold.

/// Why a tag was not made or did not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagRefusal {
    /// The key could not start a tag.
    KeyUnusable,
    /// The tag is not the tag of the row under the wall's key.
    Mismatch,
}
