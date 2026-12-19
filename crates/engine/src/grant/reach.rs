//! How far a read grant reaches.

/// How far a read grant reaches over the rows of the facts it opens: the units the reader owns or holds authority over (the read
/// tie's scope), or every unit of the wall (founder-rulings.md, the 2026-11-29 line, his "yes to three" to "What does a read grant
/// cover").
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    /// The units the agent owns or holds authority over.
    Units,
    /// Every unit of the wall.
    Wall,
}
