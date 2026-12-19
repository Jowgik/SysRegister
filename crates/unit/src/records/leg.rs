//! One leg of an act's value.

use crate::refusal::Refusal;
use base::id::Uuid;

/// One leg of an act's value: an amount in a measure. The legs of one act in one measure sum to zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leg {
    measure: Uuid,
    minor: i64,
}

impl Leg {
    /// A leg of `minor` units in `measure`.
    ///
    /// # Errors
    /// The abstract unit's refusal of an amount.
    pub fn of(measure: Uuid, minor: i64) -> Result<Self, Refusal> {
        Ok(Self { measure, minor: base::amount::parse_minor(minor)? })
    }
}
