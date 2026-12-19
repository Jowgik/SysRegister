//! The check of a stored trigger against its leaf.

use crate::proven::Proven;
use crate::refusal::Refusal;
use crate::trigger_row::Row;
use crate::trigger_unit::Trigger;
use base::fact::Fact;
use std::marker::PhantomData;

impl<M> Row<'_, M> {
    /// The leaf of the fields the row holds and the trigger's facts, in any order.
    ///
    /// # Errors
    /// `FactAttributeRepeated`; a refusal of the abstract unit when the leaf cannot be made.
    pub fn recomputed(&self, facts: Vec<Fact>) -> Result<[u8; 32], Refusal> {
        // Every field named, with no rest pattern: a field added to the row does not compile until the leaf names it, as
        // `cells` does.
        let Self { claim, source, time, transaction, under, stored: _the_leaf_this_is_held_to, mark: _ } = self;
        Trigger::leaf_of(claim, source, *time, *transaction, under, &Fact::in_order(facts)?)
    }

    /// The row held to its leaf with the trigger's facts, in any order.
    ///
    /// # Errors
    /// `FactAttributeRepeated`; `LeafMismatch` when the stored leaf is not the leaf of the fields and the facts.
    pub fn checked(self, facts: Vec<Fact>) -> Result<Trigger<M>, Refusal> {
        let facts = Fact::in_order(facts)?;
        // Every field named, with no rest pattern, as `recomputed` and `cells` do.
        let Self { claim, source, time, transaction, under, stored, mark: _ } = self;
        if Trigger::leaf_of(&claim, &source, time, transaction, &under, &facts)? == stored {
            let proven = Proven { claim: claim.into_owned(), source: source.into_owned(), time, facts };
            Ok(Trigger { proven, transaction, under: under.into_owned(), leaf: stored, mark: PhantomData })
        } else {
            Err(Refusal::LeafMismatch)
        }
    }
}
