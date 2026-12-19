//! Where a trigger of a kind comes from.

use crate::refusal::Refusal;
use crate::triggers::call::Call;
use crate::triggers::due::Due;

/// Where a trigger of the kind comes from: a closed choice, matched whole by every caller with no catch-all arm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// A key signs the trigger (design.md E1).
    Signed,
    /// The writer starts it from the wall's clock, for each unit of the kind named `follows` whose due time has come (`due`), and each
    /// firing makes `calls`.
    Scheduled {
        /// The name of the unit kind whose units are due.
        follows: String,
        /// When a unit of the kind is due.
        due: Due,
        /// What each firing calls.
        calls: Call,
    },
    /// The writer starts it after an applied act that changed a unit of the kind named `follows`, and each firing makes `calls`.
    Reacting {
        /// The name of the unit kind whose units' changes cause the firing.
        follows: String,
        /// What each firing calls.
        calls: Call,
    },
}

// An origin's number in a stored body, given once and never moved.
base::numbered!(
    data Origin, number, OriginCase, Refusal::BodyMalformed,
    Origin::Signed = 1 as Signed, Origin::Scheduled { .. } = 2 as Scheduled, Origin::Reacting { .. } = 3 as Reacting,
);

impl Origin {
    /// A scheduled origin over the units of the kind `follows`, due as `due`, calling `calls`.
    ///
    /// # Errors
    /// The abstract unit's refusal of the kind's name.
    pub fn scheduled(follows: &str, due: Due, calls: Call) -> Result<Self, Refusal> {
        Ok(Self::Scheduled { follows: base::text::named(follows)?, due, calls })
    }

    /// A reacting origin that follows the changes of units of the kind `follows`, calling `calls`.
    ///
    /// # Errors
    /// The abstract unit's refusal of the kind's name.
    pub fn reacting(follows: &str, calls: Call) -> Result<Self, Refusal> {
        Ok(Self::Reacting { follows: base::text::named(follows)?, calls })
    }
}
