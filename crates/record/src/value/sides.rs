//! The two sides of zero a unit is held to.

use super::permit::Permit;
use super::sign::Sign;
use crate::amount;
use crate::refusal::Refusal;

/// Whether a record unit may owe (below zero) and whether it may hold (above zero): set once at its start, never changed
/// (rule 4). The engine has no path that changes them; this type has no setter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sides {
    pub(super) owe: Permit,
    pub(super) hold: Permit,
}

impl Sides {
    /// The two sides a record unit declares at its start.
    #[must_use]
    pub const fn declare(owe: Permit, hold: Permit) -> Self {
        Self { owe, hold }
    }

    /// The sides of a unit that holds no value: it may neither owe nor hold (rule 4). The one statement of that pair.
    #[must_use]
    pub const fn closed() -> Self {
        Self::declare(Permit::Refused, Permit::Refused)
    }

    /// Whether the unit may owe.
    #[must_use]
    pub const fn owe(&self) -> &Permit {
        &self.owe
    }

    /// Whether the unit may hold.
    #[must_use]
    pub const fn hold(&self) -> &Permit {
        &self.hold
    }

    /// Rule 4: a balance below zero only where the unit may owe, above zero only where it may hold; zero always.
    ///
    /// # Errors
    /// `HoldingBelowZero` or `HoldingAboveZero`.
    pub fn admits(&self, balance: i64) -> Result<(), Refusal> {
        match amount::sign(balance) {
            Sign::Negative => match self.owe {
                Permit::Allowed => Ok(()),
                Permit::Refused => Err(Refusal::HoldingBelowZero),
            },
            Sign::Zero => Ok(()),
            Sign::Positive => match self.hold {
                Permit::Allowed => Ok(()),
                Permit::Refused => Err(Refusal::HoldingAboveZero),
            },
        }
    }
}
