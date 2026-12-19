//! Why a unit is held out.

use crate::cause::Held;
use crate::refusal::Refusal;

/// Why a unit is held out.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// A row of the act that touched it fails its tag (design.md E4).
    TagFailed,
    /// A row of the act that touched it is not the row its block sealed (design.md E5).
    SealFailed,
    /// The act that touched it is named by no block: its rows are named and never read.
    NotSealed,
    /// A stored command does not read, so what it touches cannot be named from it: a repeat row failing its tag is held out by its
    /// trigger, and a failing act by its transaction, each with the command's refusal, whole. The rest of the wall writes and reads go
    /// on (design.md section 11).
    CommandUnreadable(Refusal),
    /// A failing act's key end row does not read, so the origin key it ended cannot be named and would stand open: the act is held
    /// out by its transaction with the row's refusal, whole.
    KeyEndUnreadable(Refusal),
    /// A failing act has no command row stored, so what its command touched cannot be named: the act is held out by its
    /// transaction.
    CommandMissing,
    /// The wall's store is behind the head anchored for it (design.md:162): the units the act at the store's last sealed
    /// commit touched are held out until the store is restored to the head.
    StoreRolledBack,
    /// The wall's store disagrees with the anchored head, ahead of it or at its number with another head (design.md:161): the
    /// units of a transaction sealed past or against the head are held out until the store is restored to the head.
    HeadMismatch,
}

impl Why {
    /// The refusal a command touching a unit held for this reason is given: a store behind the head and one disagreeing with it
    /// each have their own code; every other failing row holds the unit out with the wall's one held code.
    #[must_use]
    pub(crate) const fn held(&self) -> Held {
        match self {
            Self::StoreRolledBack => Held::StoreRolledBack,
            Self::HeadMismatch => Held::TagOrHeadMismatch,
            Self::TagFailed
            | Self::SealFailed
            | Self::NotSealed
            | Self::CommandUnreadable(_)
            | Self::KeyEndUnreadable(_)
            | Self::CommandMissing => Held::UnitHeldOut,
        }
    }
}
