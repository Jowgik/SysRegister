//! The effect of an act before any fact is read.

use super::changed::Effect;
use crate::path::{Nets, Path};
use crate::refusal::Refusal;
use crate::start::Start;

impl Effect {
    /// What an act does before any fact is read: its starts, the declarations it makes and its paths together, each asked
    /// of itself (a start is a change, the engine's declarations, `Nets::effect_of`). Value moves only by paths. The act's
    /// facts are read from the record and join it by `with`, only when this is `Nothing`.
    ///
    /// # Errors
    /// `AmountOverflow` when a unit's net in a measure does not fit 128 bits.
    pub fn of_round<M>(starts: &[Start<M>], declared: Self, paths: &[Path]) -> Result<Self, Refusal> {
        let started = if starts.is_empty() { Self::Nothing } else { Self::Changes };
        Ok(started.with(declared).with(Nets::effect_of(paths)?))
    }
}
