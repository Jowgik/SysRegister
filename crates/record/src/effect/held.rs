//! What a unit holds of one attribute.

use crate::fact::{FactRow, Stance};
use base::fact::FactValue;

/// What the engine read of a unit's last statement of one attribute: no statement, a fact asserted with its value, or a
/// fact taken back. Absence is a case, never a default value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// The unit has never stated the attribute.
    Never,
    /// The attribute is asserted with this value.
    Asserted(FactValue),
    /// The attribute was stated and then taken back.
    Retracted,
}

impl Held {
    /// What the unit's last row of the attribute says: the row's stance and value. A unit with no row of it is `Never`.
    #[must_use]
    pub fn of_row<M>(row: &FactRow<M>) -> Self {
        match row.stance() {
            Stance::Assert => Self::Asserted(row.value().clone()),
            Stance::Retract => Self::Retracted,
        }
    }

    /// What the attribute holds after stating `value` with `stance`: an assertion holds the value; a retraction names the value
    /// it takes back, so it takes back the value held and leaves an attribute that holds another value, or none, as it was.
    #[must_use]
    pub fn after(&self, stance: Stance, value: &FactValue) -> Self {
        match (self, stance) {
            (Self::Never | Self::Asserted(_) | Self::Retracted, Stance::Assert) => Self::Asserted(value.clone()),
            (Self::Asserted(current), Stance::Retract) => {
                if current == value {
                    Self::Retracted
                } else {
                    Self::Asserted(current.clone())
                }
            }
            (unheld @ (Self::Never | Self::Retracted), Stance::Retract) => unheld.clone(),
        }
    }

    /// What the attribute holds after `statements` of it, each in the order stated: what a version leaves, whatever it states
    /// on the way.
    #[must_use]
    pub fn after_all<'a>(self, statements: impl IntoIterator<Item = (Stance, &'a FactValue)>) -> Self {
        statements.into_iter().fold(self, |held, (stance, value)| held.after(stance, value))
    }
}
