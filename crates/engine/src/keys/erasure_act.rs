//! Names the erasures of one applied act.

use crate::cause::Cause;
use crate::command::Sent;
use crate::keys::erasure::Erasure;
use crate::keys::erasure::sensitive::SensitiveErasure;
use crate::keys::identity::owner::Owner;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeSet;
use transaction::Header;
use transaction::outcome::Outcome;

/// The erasures an applied act made, by its transaction: the keys are destroyed after the act is in the record, and again from the
/// record when that is retried (ADR 0012, Atomicity).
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

    /// The erasures of a recorded act, from its transaction row and the command `sent` stored with it: none for an act the record
    /// holds as refused, which erased nothing, or for one that lists no erasure.
    ///
    /// # Errors
    /// The refusal of reading the erasures a stored body lists (`Sent::erasing`).
    pub(crate) fn recorded(header: &Header<Cause, Read>, sent: &Sent) -> Result<Option<Self>, Refusal> {
        match header.outcome() {
            Outcome::<Cause>::Applied => {}
            Outcome::<Cause>::Refused(_cause) => return Ok(None),
        }
        let erasures: Vec<SensitiveErasure> = sent.erasing()?.erasures().iter().map(Erasure::recorded).collect();
        if erasures.is_empty() { Ok(None) } else { Ok(Some(Self { transaction: header.id(), erasures })) }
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

    /// Whether the key service still holds a key an erasure of this act may name, `standing` being the owners of the keys it holds for
    /// `wall` (`KeyService::standing`): when it holds none, the act's destruction is done. A key of a value stated after the act
    /// counts here, and `Applying::destroyed` leaves it, since it alone reads the values' places in the wall's sequence.
    pub(crate) fn stands(&self, wall: Uuid, standing: &BTreeSet<Owner>) -> bool {
        self.erasures.iter().any(|erasure| erasure.owners(wall).any(|owner| standing.contains(&owner)))
    }
}
