//! A unit's start as it is stored.

use super::under::Under;
use crate::value::Sides;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// A unit's start stored: lent by the start that makes it (`Start::begin`), or read back from the store (`Start::stored`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) unit: Uuid,
    pub(super) tx: Uuid,
    pub(super) sides: Sides,
    pub(super) under: Under,
    pub(super) mark: PhantomData<M>,
}

impl<M> Start<M> {
    /// The start as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> Start<Read> {
        Start { wall: self.wall, unit: self.unit, tx: self.tx, sides: self.sides.clone(), under: self.under.clone(), mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The unit.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The transaction that started the unit.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The unit's two sides, set at its start.
    #[must_use]
    pub fn sides(&self) -> Sides {
        self.sides.clone()
    }

    /// What the unit is realized under, set at its start.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.under
    }
}

impl Start<Read> {
    /// A start read back from the store: its wall, unit, transaction, the two sides it was declared with and what it is realized under.
    #[must_use]
    pub const fn stored(wall: Uuid, unit: Uuid, tx: Uuid, sides: Sides, under: Under) -> Self {
        Self { wall, unit, tx, sides, under, mark: PhantomData }
    }
}
