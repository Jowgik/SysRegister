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
            // The names are in their order, each once (`Filter::in_states`), so one is read by its place in it.
            Self::OneOf(named) => named.binary_search_by(|each| each.as_str().cmp(held)).is_ok(),
        }
    }
}

impl Filter {
    pub(super) fn takes(&self, member: &NodeMember<'_>) -> bool {
        self.takes_of(member.kind, member.state)
    }

    /// Whether the filter takes a member of the kind `kind` in the state `state`: the one reading of its two conditions.
    pub(super) fn takes_of(&self, kind: &str, state: &str) -> bool {
        self.kind.takes(kind) && self.state.takes(state)
    }
}
