//! What a transaction kind is.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::transactions::atomicity::Atomicity;
use crate::transactions::effect::Effect;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// A transaction kind: how it is applied, the effects its transactions may have and the attributes of the facts they may state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub(super) atomicity: Atomicity,
    pub(super) effects: BTreeSet<Effect>,
    pub(super) attributes: BTreeMap<Uuid, Sensitivity>,
}

impl crate::records::Describes for Transaction {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        &self.attributes
    }
}

impl Transaction {
    /// A kind whose transactions may have `effects` and state facts of `attributes`, each marked sensitive or not. The attributes
    /// are always stated: an empty list is the developer's own choice that no transaction of the kind states a fact, never a
    /// default and never "any".
    ///
    /// # Errors
    /// `EffectsNone` for no effect: no transaction of the kind could be applied. `AttributeRepeated` for an attribute named twice.
    pub fn allowing(effects: &[Effect], attributes: &[(Uuid, Sensitivity)]) -> Result<Self, Refusal> {
        if effects.is_empty() {
            return Err(Refusal::EffectsNone);
        }
        let mut described = BTreeMap::new();
        for (attribute, mark) in attributes {
            if described.insert(*attribute, mark.clone()).is_some() {
                return Err(Refusal::AttributeRepeated);
            }
        }
        Ok(Self { atomicity: Atomicity::Whole, effects: effects.iter().cloned().collect(), attributes: described })
    }

    /// The effects the kind allows, in order: a set, so two kinds' effects are compared as sets and no list of every effect is kept.
    pub(crate) const fn effects(&self) -> &BTreeSet<Effect> {
        &self.effects
    }

    /// Whether the kind allows `effect`.
    #[must_use]
    pub fn allows(&self, effect: Effect) -> bool {
        self.effects.contains(&effect)
    }
}
