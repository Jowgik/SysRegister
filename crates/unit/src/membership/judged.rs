//! How firmly a count is judged.

use crate::membership::count::Count;

/// How firmly a count is judged. A join only grows a node and a member, so it is judged by the upper bounds; a node or member
/// that settles (a state move, a leave, the whole held design) is judged by both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judged {
    /// A node or member that only grows: judged by the upper bounds.
    Growing,
    /// A node or member that settles: judged by both bounds.
    Settled,
}

impl Judged {
    /// Whether `held` is a number `count` allows, as firmly as this judges.
    #[must_use]
    pub const fn holds(&self, count: &Count, held: usize) -> bool {
        match self {
            Self::Growing => count.within_top(held),
            Self::Settled => count.holds(held),
        }
    }
}
