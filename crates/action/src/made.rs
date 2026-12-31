//! The making of an action.

use crate::action_unit::Action;
use crate::fields::Fields;
use crate::refusal::Refusal;
use ::node::Node;
use base::fact::{Fact, Facts};
use base::id::Uuid;
use record::start::Under;
use std::marker::PhantomData;
use transaction::Header;
use transaction::outcome::Cause;

impl Action {
    /// A new action in the act whose node is `node`, by its transaction `by`, with its facts, each checked against its declaration. Its wall, its trigger, its time and its transaction are the header's own: no
    /// caller states one. It is realized under `under`, the kind and version of it: an action with no kind is not a program (design.md
    /// section 4: "every unit has a kind").
    ///
    /// # Errors
    /// `FactAttributeRepeated`; a refusal of the abstract unit when the leaf cannot be made.
    pub(crate) fn parse<C: Cause, N, F>(by: &Header<C, N>, id: Uuid, node: &Node<F>, under: Under, facts: Facts) -> Result<Self, Refusal> {
        Self::made(Fields { wall: by.wall(), id, trigger: by.trigger(), node: node.header().id(), time: by.time(), transaction: by.id(), under }, facts.in_order()?)
    }
}

impl<M> Action<M> {
    pub(crate) fn made(own: Fields, facts: Vec<Fact>) -> Result<Self, Refusal> {
        let leaf = Self::leaf_of(&own, &facts)?;
        let Fields { wall, id, trigger, node, time, transaction, under } = own;
        Ok(Self { wall, id, trigger, node, time, transaction, under, facts, leaf, mark: PhantomData })
    }
}
