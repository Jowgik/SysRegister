//! Holds what a unit's kind property carries, judged.

use crate::kind_rules::judge::judged::Judged;

/// What a unit's kind property carries, judged (`WallKinds::carried_mod`): its mod, judged, or no mod, for a unit realized under its
/// kind as the kind stands. A case of its own, so no Option stands for the unmodded unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModJudged {
    /// The unit carries a mod, judged.
    Judged(Judged),
    /// The unit carries no mod.
    NoMod,
}
