//! An outcome's number in the leaf.

/// An outcome's tag as the leaf holds it, by its number. The store holds no tag: a transaction is refused exactly when it holds a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tag {
    /// The transaction changed what it says.
    Applied,
    /// The transaction was refused.
    Refused,
}

// The tag's number in the leaf, given once and never moved: a case is never written as text.
base::numbered!(Tag, number, Applied = 1, Refused = 2);
