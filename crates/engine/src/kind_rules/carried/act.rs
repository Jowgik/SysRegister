//! Says which of the two acts carries a kind version.

use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;

/// Which of the two acts carries the version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// The project declares the version.
    Declared,
    /// A wall moves to the version.
    Moved,
}

base::numbered!(Act, number, Rule::BodyMalformed, Declared = 1, Moved = 2);

impl Act {
    /// The act a sealed act states, by its number (`ACT`).
    ///
    /// # Errors
    /// `BodyMalformed` for a value that is no number, or a number no act has.
    pub(super) fn stated(number: &FactValue) -> Result<Self, Rule> {
        Self::from_number(number.number_or(Rule::BodyMalformed)?)
    }
}
