//! Whether a filter takes a member.

use super::condition::Condition;
use super::filter::Filter;
use super::node_member::NodeMember;

impl Condition {
    /// Whether a member whose kind or state is `held` meets the condition.
    fn takes(&self, held: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Only(named) => named.as_str() == held,
        }
    }
}

impl Filter {
    pub(super) fn takes(&self, member: &NodeMember<'_>) -> bool {
        self.kind.takes(member.kind) && self.state.takes(member.state)
    }
}
