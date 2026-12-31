//! What a trigger is.

use crate::claim::{Custom, OperationKey};
use crate::proven::Proven;
use crate::source::{Source, Vouch};
use base::fact::Fact;
use base::id::Uuid;
use base::mark::Lent;
use record::start::Under;
use std::marker::PhantomData;

/// A trigger: a proven claim, with its facts, and the transaction that wrote it, its act's. It owns its proven claim, so it
/// is not `Clone` either: its act holds it and lends it. A trigger is the same trigger whatever its mark: one lent by its act
/// and one read back from the store are equal when every field is.
#[derive(Debug, Eq)]
pub struct Trigger<M = Lent> {
    pub(crate) proven: Proven,
    pub(crate) transaction: Uuid,
    pub(crate) under: Under,
    pub(crate) leaf: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl<M, N> PartialEq<Trigger<N>> for Trigger<M> {
    fn eq(&self, other: &Trigger<N>) -> bool {
        // Every field named, with no rest pattern: a field added to the trigger does not compile until equality names it.
        let Self { proven, transaction, under, leaf, mark: _ } = self;
        *proven == other.proven && *transaction == other.transaction && *under == other.under && *leaf == other.leaf
    }
}

impl Trigger {
    /// The proven claim the trigger was made from: what a transaction is made under. Only a lent trigger gives it, one made by
    /// `written` from a `Proven` that `Received::verify` or `Proven::caused` made; a trigger read back (`Row::checked`) holds the
    /// claim its stored row gave and hands no `Proven` out, so a claim read back by `Received::restored` reaches no `Proven`
    /// that `verify` did not make.
    #[must_use]
    pub const fn proven(&self) -> &Proven {
        &self.proven
    }
}

impl<M> Trigger<M> {
    /// The wall the trigger belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.proven.wall()
    }

    /// The trigger's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.proven.id()
    }

    /// The origin whose key signed it.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.proven.origin()
    }

    /// The agent it names.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.proven.agent()
    }

    /// The action it names.
    #[must_use]
    pub const fn action(&self) -> Uuid {
        self.proven.action()
    }

    /// The hash of what it asks.
    #[must_use]
    pub const fn payload(&self) -> [u8; 32] {
        self.proven.payload()
    }

    /// Its custom key, or that it has none.
    #[must_use]
    pub const fn custom(&self) -> &Custom {
        self.proven.custom()
    }

    /// The typed engine operation identity it carries, or none when it names no key.
    ///
    /// # Errors
    /// As `Claim::operation_key`.
    pub fn operation_key(&self) -> Result<Option<OperationKey>, crate::refusal::Refusal> {
        self.proven.operation_key()
    }

    /// The system time it was proven at: the writer's.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.proven.time()
    }

    /// Its source: the proof of a key, or the cause of a kind.
    #[must_use]
    pub const fn source(&self) -> &Source {
        self.proven.source()
    }

    /// What stands behind it: its proof's key, or the wall for a trigger a kind caused (`Vouch`). A trigger of either source has
    /// one, so a reader of its key does not ask which source it has.
    #[must_use]
    pub const fn proof(&self) -> Vouch<'_> {
        Vouch::of(self.proven.source(), self.proven.wall())
    }

    /// The transaction that wrote it: its act's.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// What the trigger is realized under: its kind and the version of it, a property of the unit, covered by its leaf.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.under
    }

    /// Its leaf, the one formula of `base::leaf` over every field and every fact: its hash.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }

    /// Its facts, in attribute order.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        self.proven.facts()
    }



}

impl<M> Trigger<M> {
    /// Whether `other` carries the same ask as this trigger: the same hash of what is asked, the same agent and the same
    /// action (the origin and the custom key are the lookup's). The engine holds the same three of every trigger it wrote
    /// (`Asked`, crates/engine/src/acts.rs).
    #[must_use]
    pub fn asks_as(&self, other: &Proven) -> bool {
        self.payload() == other.payload() && self.agent() == other.agent() && self.action() == other.action()
    }
}
