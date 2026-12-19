//! A trigger's row as it is stored.

use crate::claim::{Claim, Received};
use crate::refusal::Refusal;
use crate::source::{Caused, Source};
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::start::Under;
use std::borrow::Cow;
use std::marker::PhantomData;

/// A trigger's row as the store holds it, not yet held to its leaf: what the engine writes and the seal reads to compare the
/// stored leaf with the leaf of the fields and the facts. Made by its trigger, it lends the trigger's claim and proof; read
/// back, it owns them. It is made only by its trigger (`Trigger::row`) or by reading, and
/// a `Trigger` only by `checked`, so a stored row that was never checked can never stand where a proven trigger is wanted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<'a, M = Lent> {
    pub(crate) claim: Cow<'a, Claim>,
    pub(crate) source: Cow<'a, Source>,
    pub(crate) time: i64,
    pub(crate) transaction: Uuid,
    pub(crate) under: Cow<'a, Under>,
    pub(crate) stored: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl Row<'_, Read> {
    /// A trigger's row read back from the store: its claim with its proof, as `Received::restored` reads them, the writer's
    /// time, the transaction that wrote it, what it is realized under and the leaf the store holds. It is no trigger until `checked`.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when the time is before 1970.
    pub fn stored(received: Received, time: i64, transaction: Uuid, under: Under, stored: [u8; 32]) -> Result<Self, Refusal> {
        let (claim, proof) = received.parts();
        Ok(Self { claim: Cow::Owned(claim), source: Cow::Owned(Source::Signed(proof)), time: base::time::parse(time)?, transaction, under: Cow::Owned(under), stored, mark: PhantomData })
    }

    /// A trigger's row read back from the store whose source is a cause, with no proof: as `stored`, its claim, the cause, the
    /// writer's time, the transaction that wrote it, what it is realized under and the leaf the store holds. It is no trigger until
    /// `checked`.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when the time is before 1970.
    pub fn stored_caused(claim: Claim, caused: Caused, time: i64, transaction: Uuid, under: Under, stored: [u8; 32]) -> Result<Self, Refusal> {
        Ok(Self { claim: Cow::Owned(claim), source: Cow::Owned(Source::Caused(caused)), time: base::time::parse(time)?, transaction, under: Cow::Owned(under), stored, mark: PhantomData })
    }
}

impl<M> Row<'_, M> {

    /// The trigger's id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.claim.id()
    }

    /// The claim the row holds.
    #[must_use]
    pub fn claim(&self) -> &Claim {
        &self.claim
    }

    /// The source the row holds: the proof of a key, or the cause of a kind.
    #[must_use]
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// The writer's time the trigger was proven at.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The transaction that wrote the trigger.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// What the trigger is realized under, as stored.
    #[must_use]
    pub fn under(&self) -> &Under {
        &self.under
    }

    /// The leaf the store holds.
    #[must_use]
    pub const fn stored_leaf(&self) -> [u8; 32] {
        self.stored
    }
}
