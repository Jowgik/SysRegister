//! A transaction's own fields.

use crate::outcome::{Cause, Outcome};
use crate::reason::stated_reason;
use crate::refusal::Refusal;
use crate::trigged::Trigged;
use base::id::Uuid;
use base::time;
use record::start::Under;

/// A transaction's own fields, all but its paths and its leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body<C> {
    pub(crate) wall: Uuid,
    pub(crate) id: Uuid,
    pub(crate) trigger: Uuid,
    pub(crate) reason: String,
    pub(crate) time: i64,
    pub(crate) under: Under,
    pub(crate) outcome: Outcome<C>,
}

impl<C: Cause> Body<C> {
    /// A body read back from the store, each part through its own parser: the reason is held to the rule of a stated one and the
    /// outcome is read from the stored one, applied or refused with its refusal's pass path and number; with what it is realized
    /// under.
    ///
    /// # Errors
    /// `ReasonBlank`; the abstract unit's refusal of a time before 1970, and its `PassageMalformed` or `CodeUnknown` for a path
    /// and number no cause has.
    pub fn stored(wall: Uuid, id: Uuid, trigger: Uuid, reason: &str, time: i64, under: Under, outcome: &Outcome<(&[u8], i64)>) -> Result<Self, Refusal> {
        Ok(Self { wall, id, trigger, reason: stated_reason(reason)?, time: time::parse(time)?, under, outcome: Outcome::stored(outcome)? })
    }

    /// A new body under the trigger `by`: its reason is held to the rule of a stated one.
    ///
    /// # Errors
    /// `ReasonBlank`; `TextHoldsNul`; `TextTooLong`; the abstract unit's refusal of a time before 1970 (`base::time::parse`).
    pub(crate) fn of(by: &Trigged, id: Uuid, reason: &str, time: i64, under: Under, outcome: Outcome<C>) -> Result<Self, Refusal> {
        Ok(Self { wall: by.wall, id, trigger: by.trigger, reason: stated_reason(reason)?, time: time::parse(time)?, under, outcome })
    }
}
