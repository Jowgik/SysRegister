//! The effect of stating a fact.

use super::changed::Effect;
use super::held::Held;
use crate::fact::Stance;
use base::fact::FactValue;

impl Effect {
    /// The effect of stating `value` with `stance` on a unit that `held` says what about.
    #[must_use]
    pub fn of_fact(held: &Held, stance: Stance, value: &FactValue) -> Self {
        Self::between(held, &held.clone().after(stance, value))
    }

    /// The effect of a unit's statements of one attribute, from what it held before them to what they leave: a change only
    /// when the attribute ends holding other than it held (rule 1, judged on what the act leaves, so statements that end
    /// where they began change nothing).
    #[must_use]
    pub fn between(before: &Held, after: &Held) -> Self {
        match (before, after) {
            (Held::Asserted(was), Held::Asserted(now)) => {
                if was == now {
                    Self::Nothing
                } else {
                    Self::Changes
                }
            }
            (Held::Never | Held::Retracted, Held::Never | Held::Retracted) => Self::Nothing,
            (Held::Asserted(_), Held::Never | Held::Retracted) | (Held::Never | Held::Retracted, Held::Asserted(_)) => Self::Changes,
        }
    }
}
