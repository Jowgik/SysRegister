//! Is one effect of a transaction as the file writes it.

use serde::Deserialize;
use unit::transactions::Effect;

/// What a transaction may do, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectWord {
    /// Value moves by a path.
    Value,
    /// A fact is stated or taken back.
    Fact,
    /// A member joins or leaves a node.
    Membership,
}

impl EffectWord {
    /// The engine's effect.
    pub(super) const fn effect(&self) -> Effect {
        match self {
            Self::Value => Effect::Value,
            Self::Fact => Effect::Fact,
            Self::Membership => Effect::Membership,
        }
    }
}
