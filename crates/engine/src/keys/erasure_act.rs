//! Holds the erasures of one applied act until its batch commits.

use crate::keys::erasure::sensitive::SensitiveErasure;
use base::id::Uuid;

/// The erasures an applied act made, by its transaction, held until its batch commits: the keys are destroyed after the act is in the
/// record, and again from the record when that is retried (ADR 0012, Atomicity).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErasureAct {
    transaction: Uuid,
    erasures: Vec<SensitiveErasure>,
}

impl ErasureAct {
    /// The erasures `erasures` of the act `transaction`.
    #[must_use]
    pub(crate) const fn of(transaction: Uuid, erasures: Vec<SensitiveErasure>) -> Self {
        Self { transaction, erasures }
    }

    /// The act's transaction.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The erasures, each held to the facts marked sensitive.
    #[must_use]
    pub fn erasures(&self) -> &[SensitiveErasure] {
        &self.erasures
    }
}
