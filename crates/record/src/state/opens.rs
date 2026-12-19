//! What a change's field list opens with.

/// What a change's field list opens with, so a fact's fields and a holding's can never read as each other's: a closed set,
/// numbered once, here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opens {
    /// A fact's fields follow.
    Fact,
    /// A holding's fields follow.
    Holding,
}

impl Opens {
    /// The number the leaf takes, given once.
    #[must_use]
    pub const fn number(&self) -> i64 {
        match self {
            Self::Fact => 1,
            Self::Holding => 2,
        }
    }
}
