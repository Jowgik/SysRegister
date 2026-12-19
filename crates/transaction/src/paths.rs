//! What a list of paths does to value.

use crate::refusal::Refusal;
use record::effect::Effect;
use record::path::{Nets, Path};

/// What a list of paths comes to, asked of the paths themselves (audit O16): a transaction's, an act's not yet made into
/// one, or a stored transaction's read back. The rules are the paths' own, never a function a caller hands the paths to.
pub trait Paths {
    /// What the paths do to value (rule 1): in each measure every unit gains the amounts of the paths that reach it and
    /// loses those of the paths that leave it, so a path from a unit to itself, a path of zero and two paths that undo
    /// each other move nothing. The paths change something exactly when some unit's net in some measure is not zero.
    ///
    /// # Errors
    /// The record unit's `AmountOverflow` when a unit's net does not fit 128 bits.
    fn effect(&self) -> Result<Effect, Refusal>;
}

impl Paths for [Path] {
    fn effect(&self) -> Result<Effect, Refusal> {
        Ok(Nets::effect_of(self)?)
    }
}
