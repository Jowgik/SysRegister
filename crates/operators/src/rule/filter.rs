//! Which members of a node an aggregate reads, as it is stated.

use super::condition::Condition;

/// Which members of a node an aggregate reads: those of a kind, those in a state, both, or all. Stated, never assumed.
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
