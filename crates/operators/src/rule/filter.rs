//! Which members of a node an aggregate reads, as it is stated.

use super::condition::Condition;
use std::collections::BTreeSet;

/// Which members of a node an aggregate reads: those of a kind, those in a state or in one of several, both, or all. Stated,
/// never assumed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub(super) kind: Condition,
    pub(super) state: Condition,
}

impl Filter {
    /// Every member of the node.
    #[must_use]
    pub const fn all() -> Self {
        Self { kind: Condition::Any, state: Condition::Any }
    }

    /// The members of the kind named `kind`, besides the filter's other conditions. The name passes the one check of a name,
    /// `base::text::named`, as every kind's name does.
    ///
    /// # Errors
    /// `TextHoldsNul` or `TextTooLong`.
    pub fn of_kind(mut self, kind: &str) -> Result<Self, base::refusal::Refusal> {
        self.kind = Condition::Only(base::text::named(kind)?);
        Ok(self)
    }

    /// The members in the state `state`, besides the filter's other conditions. The name passes the one check of a name,
    /// `base::text::named`, as every state's name does.
    ///
    /// # Errors
    /// `TextHoldsNul` or `TextTooLong`.
    pub fn in_state(mut self, state: &str) -> Result<Self, base::refusal::Refusal> {
        self.state = Condition::Only(base::text::named(state)?);
        Ok(self)
    }

    /// The members in one of the states `first` and `others`, besides the filter's other conditions (ADR 0020, decision 2). Each name
    /// passes the one check of a name, `base::text::named`, as every state's name does. At least one state is named by the
    /// signature, so no filter names none. The states are a set: one named again is the same state, and one state alone is the
    /// condition `in_state` makes, so one meaning has one form in a rule's bytes.
    ///
    /// # Errors
    /// `TextHoldsNul` or `TextTooLong`.
    pub fn in_states(mut self, first: &str, others: &[&str]) -> Result<Self, base::refusal::Refusal> {
        let first = base::text::named(first)?;
        let mut named = BTreeSet::from([first.clone()]);
        for state in others {
            let _new = named.insert(base::text::named(state)?);
        }
        self.state = if named.len() == 1 { Condition::Only(first) } else { Condition::OneOf(named.into_iter().collect()) };
        Ok(self)
    }

    /// The filter's condition on a member's kind.
    #[must_use]
    pub const fn kind(&self) -> &Condition {
        &self.kind
    }

    /// The filter's condition on a member's state.
    #[must_use]
    pub const fn state(&self) -> &Condition {
        &self.state
    }
}
