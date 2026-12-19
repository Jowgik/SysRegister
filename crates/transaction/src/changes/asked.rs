//! What an act asks beyond its transaction.

/// What an act asks that the transaction does not hold: the memberships it joins, leaves or begins, the units it starts, and the
/// facts it states beyond its transaction's own (its starts' but the state of each, its changes', its nodes', its action's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub(super) memberships: usize,
    pub(super) starts: usize,
    pub(super) facts: usize,
}

impl Asked {
    /// An act's memberships, starts and facts beyond its transaction's own, as counted.
    #[must_use]
    pub const fn of(memberships: usize, starts: usize, facts: usize) -> Self {
        Self { memberships, starts, facts }
    }

    /// An act that asks none of them.
    #[must_use]
    pub const fn none() -> Self {
        Self::of(0, 0, 0)
    }
}
