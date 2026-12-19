//! The rule that a transaction changes something.

use crate::refusal::Refusal;
use record::effect::Effect;

/// Rule 1, "a transaction exists only when something changes", asked of the effect itself: the effect is the record's
/// (`record::effect::Effect`), the refusal is the transaction's, so the rule is this crate's trait on the record's type.
pub trait Required {
    /// This effect, every effect of a command together (its paths' `Paths::effect`, its facts and its starts), as a
    /// transaction requires it.
    ///
    /// # Errors
    /// `ChangesNothing` when the effect is `Nothing`.
    fn required(self) -> Result<(), Refusal>;
}

impl Required for Effect {
    fn required(self) -> Result<(), Refusal> {
        match self {
            Self::Changes => Ok(()),
            Self::Nothing => Err(Refusal::ChangesNothing),
        }
    }
}
