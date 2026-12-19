//! What an action is.

use base::fact::Fact;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::start::Under;
use std::marker::PhantomData;

/// An action: the one step of an act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action<M = Lent> {
    pub(crate) wall: Uuid,
    pub(crate) id: Uuid,
    pub(crate) trigger: Uuid,
    pub(crate) node: Uuid,
    pub(crate) time: i64,
    pub(crate) transaction: Uuid,
    pub(crate) under: Under,
    pub(crate) facts: Vec<Fact>,
    pub(crate) leaf: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl<M> Action<M> {
    /// The action as the store holds it once written: read, never lent again.
    #[must_use]
    pub fn kept(&self) -> Action<Read> {
        Action { wall: self.wall, id: self.id, trigger: self.trigger, node: self.node, time: self.time, transaction: self.transaction, under: self.under.clone(), facts: self.facts.clone(), leaf: self.leaf, mark: PhantomData }
    }

    /// What the action is realized under: its kind and the version of it, a property of the unit, covered by its leaf.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.under
    }

    /// The facts, in attribute order.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The action's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The trigger.
    #[must_use]
    pub const fn trigger(&self) -> Uuid {
        self.trigger
    }

    /// The act's node.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The writer's time.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The act's transaction: the id of the transaction the act took.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The action's leaf: its hash.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }
}
