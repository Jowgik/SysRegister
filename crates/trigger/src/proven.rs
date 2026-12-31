//! A claim whose proof was checked.

use crate::claim::{Claim, Custom, OperationKey, Proof};
use crate::refusal::Refusal;
use crate::source::{Caused, Source};
use base::fact::{Fact, Facts};
use base::id::Uuid;

/// A claim whose proof was checked at the writer's time, with its facts: what `Received::verify` gives. It holds no
/// transaction yet, so it has no leaf and no row: the act makes the `Trigger` from it and its transaction. It has one owner,
/// the act it begins: it is not `Clone`, so one proof gives one proven claim, which moves into its trigger.
#[derive(Debug, PartialEq, Eq)]
pub struct Proven {
    pub(crate) claim: Claim,
    pub(crate) source: Source,
    pub(crate) time: i64,
    pub(crate) facts: Vec<Fact>,
}

impl Proven {
    /// A claim whose proof was checked at `time`, with its facts: the place a signed proven claim is made.
    pub(crate) fn of(claim: Claim, proof: Proof, time: i64, facts: Facts) -> Result<Self, Refusal> {
        let facts = facts.in_order()?;
        Ok(Self { claim, source: Source::Signed(proof), time, facts })
    }

    /// A claim no key signs, caused by a kind (`Caused`), at `time`, with its facts: the place a caused proven claim is made. The
    /// engine's writer is its one caller: it holds the kind in force and starts the act itself (crates/engine/src/timed.rs).
    ///
    /// # Errors
    /// `FactAttributeRepeated` when two facts state one attribute.
    pub fn caused(claim: Claim, caused: Caused, time: i64, facts: Facts) -> Result<Self, Refusal> {
        let facts = facts.in_order()?;
        Ok(Self { claim, source: Source::Caused(caused), time, facts })
    }

    /// The wall the trigger belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.claim.wall()
    }

    /// The trigger's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.claim.id()
    }

    /// The origin whose key signed it.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.claim.origin()
    }

    /// The agent it names.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.claim.agent()
    }

    /// The action it names.
    #[must_use]
    pub const fn action(&self) -> Uuid {
        self.claim.action()
    }

    /// The hash of what it asks.
    #[must_use]
    pub const fn payload(&self) -> [u8; 32] {
        self.claim.payload()
    }

    /// Its custom key, or that it has none.
    #[must_use]
    pub const fn custom(&self) -> &Custom {
        self.claim.custom()
    }

    /// The typed engine operation identity it carries, or none when it names no key.
    ///
    /// # Errors
    /// As `Claim::operation_key`.
    pub fn operation_key(&self) -> Result<Option<OperationKey>, Refusal> {
        self.claim.operation_key()
    }

    /// The system time it was proven at: the writer's.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// Its source: the proof of a key, or the cause of a kind.
    #[must_use]
    pub const fn source(&self) -> &Source {
        &self.source
    }


    /// Its facts, in attribute order.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }
}
