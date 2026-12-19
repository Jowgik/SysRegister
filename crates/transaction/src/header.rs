//! A transaction's header.

use crate::body::Body;
use crate::outcome::{Cause, Outcome};
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::start::Under;
use std::marker::PhantomData;

/// A transaction's header: its fields and the leaf of the whole transaction, its paths included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header<C, M = Lent> {
    pub(crate) body: Body<C>,
    pub(crate) leaf: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl<C: Cause> Header<C, Read> {
    /// A header read back from the store: its fields as `Body::stored` reads them, and the leaf the store holds.
    #[must_use]
    pub const fn stored(body: Body<C>, leaf: [u8; 32]) -> Self {
        Self { body, leaf, mark: PhantomData }
    }
}

impl<C: Cause, M> Header<C, M> {
    /// The header as the store holds it once written: read, never lent again.
    #[must_use]
    pub fn kept(&self) -> Header<C, Read> {
        Header { body: self.body.clone(), leaf: self.leaf, mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.body.wall
    }

    /// The transaction's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.body.id
    }

    /// The trigger it was made under.
    #[must_use]
    pub const fn trigger(&self) -> Uuid {
        self.body.trigger
    }

    /// Why.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.body.reason
    }

    /// The writer's time.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.body.time
    }

    /// What it came to.
    #[must_use]
    pub fn outcome(&self) -> Outcome<C> {
        self.body.outcome.clone()
    }

    /// What the transaction is realized under: its kind and the version of it, a property of the unit, covered by its leaf.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.body.under
    }

    /// The leaf of the whole transaction, its paths included.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }

    /// The header checked against the trigger it names, by that trigger's wall and id: the same wall and trigger id. The
    /// agent and the action are the trigger's own, read through it.
    ///
    /// # Errors
    /// `TriggerDisagrees` when the wall or the trigger id differs.
    pub fn agrees_with(&self, wall: Uuid, trigger: Uuid) -> Result<(), Refusal> {
        let body = &self.body;
        if body.wall == wall && body.trigger == trigger {
            Ok(())
        } else {
            Err(Refusal::TriggerDisagrees)
        }
    }
}
