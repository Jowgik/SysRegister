//! Holds a node the act touches, as its rules read it after the act.

use crate::kind_rules::act_plan::heard::Heard;
use base::fact::Fact;

/// A node the act touches, as its rules read it after the act: its facts and its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub(super) facts: Vec<Fact>,
    pub(super) members: Vec<Heard>,
}

impl Seen {
    /// The node's facts after the act.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// The node's members after the act.
    #[must_use]
    pub fn members(&self) -> &[Heard] {
        &self.members
    }
}
