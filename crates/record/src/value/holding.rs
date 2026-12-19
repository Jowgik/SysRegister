//! One unit's balance in one measure.

use super::sides::Sides;
use crate::amount;
use crate::refusal::Refusal;
use base::id::Uuid;

/// One record unit's balance in one measure, as the engine read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    pub(super) measure: Uuid,
    pub(super) balance: i64,
}

impl Holding {
    /// The holding the first change to a unit in a measure opens: the change states the balance, which is the amount of
    /// the net of the paths that reach the unit less those that leave it. A holding is opened only by a path; nothing here
    /// reads an absent holding as a zero.
    ///
    /// # Errors
    /// `HoldingBelowZero` or `HoldingAboveZero` (rule 4).
    pub fn open(sides: &Sides, measure: Uuid, balance: i64) -> Result<Self, Refusal> {
        sides.admits(balance)?;
        Ok(Self { measure, balance })
    }

    /// This holding after a net of `amount` in its own measure: the net is in the holding's measure by construction, since
    /// it carries no measure of its own here.
    ///
    /// # Errors
    /// `AmountOverflow`; `HoldingBelowZero` or `HoldingAboveZero` (rule 4).
    pub fn after(&self, sides: &Sides, amount: i64) -> Result<Self, Refusal> {
        let net = i128::from(self.balance).checked_add(i128::from(amount)).ok_or(Refusal::AmountOverflow)?;
        let balance = amount::of_net(net)?;
        sides.admits(balance)?;
        Ok(Self { measure: self.measure, balance })
    }

    /// The holding's measure.
    #[must_use]
    pub const fn measure(&self) -> Uuid {
        self.measure
    }

    /// The holding's balance.
    #[must_use]
    pub const fn balance(&self) -> i64 {
        self.balance
    }
}
