//! One condition of a filter.

use crate::refusal::Refusal;

/// One condition of a filter, on a member's kind or on its state: any, or only the one named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    /// Any kind, or any state.
    Any,
    /// Only the kind, or only the state, of this name: made only by `Filter::of_kind` and `Filter::in_state`, through the one
    /// check of a name, and matched outside this crate with `..`.
    #[non_exhaustive]
    Only(String),
}

// A condition's number in a rule's bytes, given once and never moved.
base::numbered!(data Condition, number, ConditionCase, Refusal::ConditionUnknown, Condition::Any = 1 as Any, Condition::Only(_) = 2 as Only);
