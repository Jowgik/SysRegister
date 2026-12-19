//! Makes the facts the front states.

use crate::refusal::Refusal;
use crate::state::attribute::STATE;
use crate::state::state_name::State;
use base::fact::FactValue;
use base::id::Uuid;
use engine::command::FactAsk;
use record::fact::Stance;

impl State {
    /// The name as a fact's value.
    ///
    /// # Errors
    /// The abstract unit's refusal of the text.
    pub fn value(self) -> Result<FactValue, Refusal> {
        Ok(FactValue::text(self.text())?)
    }

    /// The fact that puts a unit in this state.
    ///
    /// # Errors
    /// As `value`.
    pub fn stated(self) -> Result<FactAsk, Refusal> {
        Ok(FactAsk::new(STATE, self.value()?, Stance::Assert))
    }
}

/// An id as a fact's value: its sixteen bytes.
///
/// # Errors
/// The abstract unit's refusal of the bytes.
pub fn id(id: Uuid) -> Result<FactValue, Refusal> {
    Ok(FactValue::bytes(id.as_bytes())?)
}
