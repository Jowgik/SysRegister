//! An action's row as it is stored.

use crate::fields::Fields;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::time;
use record::start::Under;
use std::marker::PhantomData;

/// An action's row as the store holds it, not yet held to its leaf and its facts: what the engine writes and the seal
/// reads. It is made only by its action (`Action::row`) or by reading, and an `Action` only by `assemble`, so a stored row
/// that was never checked can never stand where an action is wanted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<M = Lent> {
    pub(crate) wall: Uuid,
    pub(crate) id: Uuid,
    pub(crate) trigger: Uuid,
    pub(crate) node: Uuid,
    pub(crate) time: i64,
    pub(crate) transaction: Uuid,
    pub(crate) under: Under,
    pub(crate) stored: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl Row<Read> {
    /// An action's row read back from the store: its fields, its time through its own parser, and the leaf the store holds. It is no
    /// action until `assemble`.
    ///
    /// # Errors
    /// The abstract unit's refusal of a time before 1970.
    pub fn stored(own: Fields, stored: [u8; 32]) -> Result<Self, Refusal> {
        let Fields { wall, id, trigger, node, time, transaction, under } = own;
        Ok(Self { wall, id, trigger, node, time: time::parse(time)?, transaction, under, stored, mark: PhantomData })
    }
}

impl<M> Row<M> {
    /// The wall, as stored.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The action's id, as stored.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The trigger, as stored.
    #[must_use]
    pub const fn trigger(&self) -> Uuid {
        self.trigger
    }

    /// The act's node, as stored.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The writer's time, as stored.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The act's transaction, as stored.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// What the action is realized under, as stored.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.under
    }

    /// The leaf the store holds, not yet held to the row's fields and facts: `assemble` does that.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.stored
    }
}
