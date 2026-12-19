//! The erasures a content makes.

/// The erasures a content makes (ADR 0012 step 2), held by the contract version it was signed under: a content of a contract before
/// 15 has no list, and its hash and stored bytes are as they were made then; from contract 15 the list is a part of the content,
/// hashed with its count and stored after every other part, an empty list included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Erasing {
    /// A content of a contract before 15: no list, nothing hashed or stored for it.
    Unlisted,
    /// A content of contract 15 or later: the erasures it makes, in the order asked.
    Listed(Vec<crate::keys::Erasure>),
}

impl Erasing {
    /// The erasures, none for a content with no list.
    #[must_use]
    pub fn erasures(&self) -> &[crate::keys::Erasure] {
        match self {
            Self::Unlisted => &[],
            Self::Listed(erasures) => erasures,
        }
    }

    /// The list with `erasure` added: a content with no list takes one.
    #[must_use]
    pub(super) fn with(self, erasure: crate::keys::Erasure) -> Self {
        match self {
            Self::Unlisted => Self::Listed(vec![erasure]),
            Self::Listed(mut erasures) => {
                erasures.push(erasure);
                Self::Listed(erasures)
            }
        }
    }
}
