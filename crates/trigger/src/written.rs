//! The making of a trigger by its act.

use crate::proven::Proven;
use crate::refusal::Refusal;
use crate::trigger_unit::Trigger;
use base::id::Uuid;
use record::start::Under;
use std::marker::PhantomData;

impl Trigger {
    /// The trigger `proven` makes, written by the transaction `transaction`: the one place a new trigger is made, by its act
    /// from the id of its transaction, which the act has held to the claim's wall and id. It takes a `Proven`,
    /// which only `Received::verify` makes, so no trigger is written of a claim whose proof was not checked (design.md E7).
    ///
    /// It is made under `under`, the kind and version it is realized under, a property of the unit and covered by its leaf (design.md
    /// section 4: "every unit has a kind"; 4.7: "a unit's hash covers the kind and version it holds"): a trigger with no kind is
    /// not a program.
    ///
    /// # Errors
    /// A refusal of the abstract unit when the leaf cannot be made.
    pub fn written(proven: Proven, transaction: Uuid, under: Under) -> Result<Self, Refusal> {
        // Every field named, with no rest pattern: a field added to the proven claim does not compile until the leaf names it.
        let Proven { claim, source, time, facts } = &proven;
        let leaf = Self::leaf_of(claim, source, *time, transaction, &under, facts)?;
        // The proven claim moves into the trigger it makes: no copy of it is kept.
        Ok(Self { proven, transaction, under, leaf, mark: PhantomData })
    }
}
