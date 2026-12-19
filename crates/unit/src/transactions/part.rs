//! One part of a transaction, with what the unit that judges it found.

use crate::refusal::Refusal;
use crate::transactions::effect::Effect;

/// One part of a transaction, with what the unit that judges it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub(super) effect: Effect,
    pub(super) verdict: Result<(), Refusal>,
}

impl Part {
    /// A part of `effect` that its unit admitted.
    #[must_use]
    pub const fn admitted(effect: Effect) -> Self {
        Self { effect, verdict: Ok(()) }
    }

    /// A part of `effect` that its unit refused with `refusal`.
    #[must_use]
    pub const fn refused(effect: Effect, refusal: Refusal) -> Self {
        Self { effect, verdict: Err(refusal) }
    }
}
