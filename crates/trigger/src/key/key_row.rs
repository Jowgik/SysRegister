//! A key's row as it is stored.

use super::public_key::PublicKey;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// A key row as the store holds it: a public key of an origin in a wall and the time it starts. It is made from a public key
/// only, so no private key can be written, and it is never updated or deleted; a later `KeyEndRow` ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) public: PublicKey,
    pub(super) start: i64,
    tx: Uuid,
    mark: PhantomData<M>,
}

impl KeyRow {
    /// The row of `public` in `wall`, valid from `start`, begun by the act of transaction `tx`.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `start` is before 1970.
    pub fn new(wall: Uuid, tx: Uuid, public: PublicKey, start: i64) -> Result<Self, Refusal> {
        Self::parsed(wall, tx, public, start)
    }
}

impl KeyRow<Read> {
    /// A key row read back from the store: its wall, the transaction that began it, its public key and its start, each
    /// already through its own parser, the start through the one parser of a time here. A read row is never one an act lends:
    /// the store never writes it.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `start` is before 1970.
    pub fn stored(wall: Uuid, tx: Uuid, public: PublicKey, start: i64) -> Result<Self, Refusal> {
        Self::parsed(wall, tx, public, start)
    }
}

impl<M> KeyRow<M> {
    /// The one body of a key row, lent or read: the start through the one parser of a time.
    fn parsed(wall: Uuid, tx: Uuid, public: PublicKey, start: i64) -> Result<Self, Refusal> {
        Ok(Self { wall, public, start: base::time::parse(start)?, tx, mark: PhantomData })
    }

    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> KeyRow<Read> {
        KeyRow { wall: self.wall, public: self.public.clone(), start: self.start, tx: self.tx, mark: PhantomData }
    }

    /// The transaction of the act that began the key.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The wall the key belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The public key.
    #[must_use]
    pub const fn public(&self) -> &PublicKey {
        &self.public
    }

    /// The time the key starts.
    #[must_use]
    pub const fn start(&self) -> i64 {
        self.start
    }
}
