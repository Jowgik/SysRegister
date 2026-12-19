//! The id a claim is given.

use base::id::{self, Uuid};

/// The claim's id, given or not: given, the same input then signs the same bytes; not given, one is issued when it is signed.
#[derive(Debug, Clone)]
pub enum Claimed {
    /// The id given.
    Given(Uuid),
    /// None given: a new one is issued.
    Issued,
}

impl Claimed {
    /// The id the claim names: the one given, or one issued now.
    pub(crate) fn id(self) -> Uuid {
        match self {
            Self::Given(given) => given,
            Self::Issued => id::issue(),
        }
    }
}
