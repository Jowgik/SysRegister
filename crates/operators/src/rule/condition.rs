//! One condition of a filter.

use crate::refusal::Refusal;

/// One condition of a filter, on a member's kind or on its state: any, only the one named, or one of several named states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    /// Any kind, or any state.
    Any,
    /// Only the kind, or only the state, of this name: made only by `Filter::of_kind`, `Filter::in_state` and
    /// `Filter::in_states`, through the one check of a name, and matched outside this crate with `..`.
    #[non_exhaustive]
    Only(String),
    /// One of these states, two or more, each held once and in the order of their names (ADR 0020, decision 2): made only by
    /// `Filter::in_states`, through the one check of a name, and matched outside this crate with `..`.
    #[non_exhaustive]
    OneOf(Box<[String]>),
}

/// A condition is as large as the name `Only` holds, and so is one that may be absent: `OneOf`'s two words, where its names are and
/// how many, lie beside the word of a `String` whose spare values tell the cases apart. So a filter over several states makes no
/// rule, clause or command that holds a filter larger; a case that would is a build error here (an array of one length against
/// one of another).
const _: [(); size_of::<String>()] = [(); size_of::<Condition>()];
const _: [(); size_of::<String>()] = [(); size_of::<Option<Condition>>()];

// A condition's number in a rule's bytes, given once and never moved.
base::numbered!(
    data Condition,
    number,
    ConditionCase,
    Refusal::ConditionUnknown | SentConditionUnknown,
    Condition::Any = 1 as Any,
    Condition::Only(_) = 2 as Only,
    Condition::OneOf(_) = 3 as OneOf
);
