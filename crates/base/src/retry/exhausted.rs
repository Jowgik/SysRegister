//! What tries that ran out are.

/// A thing tried as often as its policy allows, each try failed: how many tries, and the last one's failure. Made only by
/// `Tries::failed`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exhausted<F> {
    pub(super) tries: u32,
    pub(super) last: F,
}

impl<F> Exhausted<F> {
    /// How many tries were made.
    #[must_use]
    pub const fn tries(&self) -> u32 {
        self.tries
    }

    /// The last try's failure.
    #[must_use]
    pub const fn last(&self) -> &F {
        &self.last
    }
}
