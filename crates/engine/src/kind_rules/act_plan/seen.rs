//! Holds a node the act touches, as its rules read it after the act.

use crate::kind_rules::act_plan::heard::Heard;
use base::fact::Fact;

/// A node the act touches, as its rules read it after the act: its facts and, when a rule of its kind reads the members' own facts
/// (`Rules::reads_members`), its members. A rule that only counts them reads the node's count (`Block::heads_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub(super) facts: Vec<Fact>,
    pub(super) members: Option<Vec<Heard>>,
}

impl Seen {
    /// The node's facts after the act.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// The node's members after the act, when a rule of its kind reads their facts.
    #[must_use]
    pub fn members(&self) -> Option<&[Heard]> {
        self.members.as_deref()
    }
}
