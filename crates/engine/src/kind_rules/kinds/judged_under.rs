//! Says which kinds an act is judged under.

use crate::kind_rules::kinds::wall_kinds::WallKinds;

/// The kinds an act is judged under, as its caller states them: whether they are the ones in force on the wall, under which the writer's
/// memory keeps its counts of members (ADR 0020, decision 5), or others. A count is read by this case, so none kept under one set of
/// kinds answers for another.
#[derive(Debug, Clone)]
pub enum JudgedUnder<'k> {
    /// The kinds in force on the wall, as the writer's memory holds them: a count is the one kept.
    InForce(&'k WallKinds),
    /// Other kinds, which may name another attribute as a member's state: those an act that carries a version puts in force, or those of a
    /// caller that holds no writer's memory. A count is made by reading each member.
    Other(&'k WallKinds),
}

impl<'k> JudgedUnder<'k> {
    /// The kinds.
    #[must_use]
    pub const fn kinds(&self) -> &'k WallKinds {
        match self {
            Self::InForce(kinds) | Self::Other(kinds) => kinds,
        }
    }
}
