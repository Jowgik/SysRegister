//! A node's own row.

use base::id::Uuid;
use base::mark::{Lent, Read};
use record::start::Under;
use std::marker::PhantomData;

/// A node's row: its wall, its id and what it is realized under, its kind and the version of it (a property of the node held
/// once, as a unit's is, with no `Option`: every node has a kind, design.md section 4). Its time, hash and state are its versions'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header<M = Lent> {
    pub(crate) wall: Uuid,
    pub(crate) id: Uuid,
    pub(crate) under: Under,
    pub(crate) mark: PhantomData<M>,
}

impl Header<Read> {
    /// A node's row read back from the store.
    #[must_use]
    pub const fn stored(wall: Uuid, id: Uuid, under: Under) -> Self {
        Self { wall, id, under, mark: PhantomData }
    }
}

impl<M> Header<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> Header<Read> {
        Header { wall: self.wall, id: self.id, under: self.under.clone(), mark: PhantomData }
    }

    /// What the node is realized under: its kind and the version of it.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.under
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The node's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }
}
