//! A key's row as it is stored.

use super::key_meta::KeyMeta;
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
    pub(super) meta: Option<KeyMeta>,
    tx: Uuid,
    mark: PhantomData<M>,
}

impl KeyRow {
    /// The row of `public` in `wall`, valid from `start`, begun by the act of transaction `tx`.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `start` is before 1970.
    pub fn new(wall: Uuid, tx: Uuid, public: PublicKey, start: i64) -> Result<Self, Refusal> {
        Ok(Self { wall, public, start: base::time::parse(start)?, meta: None, tx, mark: PhantomData })
    }

    /// The row of `public` in `wall`, valid from `start`, begun by the act of transaction `tx`, with the metadata its begin act
    /// records.
    #[must_use]
    pub fn named(wall: Uuid, tx: Uuid, public: PublicKey, start: i64, meta: KeyMeta) -> Self {
        Self { wall, public, start, meta: Some(meta), tx, mark: PhantomData }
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
        Ok(Self { wall, public, start: base::time::parse(start)?, meta: None, tx, mark: PhantomData })
    }

    /// A key row read back from the store, with the metadata its key's begin act recorded.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `start` is before 1970.
    pub fn stored_named(wall: Uuid, tx: Uuid, public: PublicKey, start: i64, meta: KeyMeta) -> Result<Self, Refusal> {
        Ok(Self { wall, public, start: base::time::parse(start)?, meta: Some(meta), tx, mark: PhantomData })
    }
}

impl<M> KeyRow<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> KeyRow<Read> {
        KeyRow { wall: self.wall, public: self.public.clone(), start: self.start, meta: self.meta.clone(), tx: self.tx, mark: PhantomData }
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

    /// The metadata the key's begin act records, none for a key begun before keys carried metadata.
    #[must_use]
    pub const fn meta(&self) -> Option<&KeyMeta> {
        self.meta.as_ref()
    }

    /// The row with the metadata its begin act records attached in memory: the stored row keeps the seven key columns and its old
    /// row tag, and the metadata is read back from the signed begin act.
    #[must_use]
    pub fn with_meta(mut self, meta: KeyMeta) -> Self {
        self.meta = Some(meta);
        self
    }
}
