//! A key's end as it is stored.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// An end of a key: a new row that names the key it ends and the time it ends. The key's own row is never touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEndRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) key: Uuid,
    pub(super) at: i64,
    tx: Uuid,
    mark: PhantomData<M>,
}

impl KeyEndRow {
    /// The end of `key` in `wall` at `at`, made by the act of transaction `tx`.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `at` is before 1970.
    pub fn new(wall: Uuid, tx: Uuid, key: Uuid, at: i64) -> Result<Self, Refusal> {
        Self::parsed(wall, tx, key, at)
    }
}

impl KeyEndRow<Read> {
    /// An end row read back from the store, each part through its own parser, the time through the one parser of a time here.
    /// A read row is never one an act lends.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `at` is before 1970.
    pub fn stored(wall: Uuid, tx: Uuid, key: Uuid, at: i64) -> Result<Self, Refusal> {
        Self::parsed(wall, tx, key, at)
    }
}

impl<M> KeyEndRow<M> {
    /// The one body of an end row, lent or read: the time through the one parser of a time.
    fn parsed(wall: Uuid, tx: Uuid, key: Uuid, at: i64) -> Result<Self, Refusal> {
        Ok(Self { wall, key, at: base::time::parse(at)?, tx, mark: PhantomData })
    }

    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub const fn kept(&self) -> KeyEndRow<Read> {
        KeyEndRow { wall: self.wall, key: self.key, at: self.at, tx: self.tx, mark: PhantomData }
    }

    /// The transaction of the act that ended the key.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The wall the key belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The key it ends.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The time the key ends.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }
}
