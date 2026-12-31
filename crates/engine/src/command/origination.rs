//! Where a command's trigger comes from.

use crate::command::initiated::Initiated;
use crate::command::written::Written;
use base::id::Uuid;
use std::sync::Arc;
use trigger::claim::{OperationKey, Received, Signer};
use trigger::refusal::Refusal as TriggerRefusal;

/// Where a command's trigger comes from (design.md E1, section 6 step 1): the origin's own signer, which signs the hash of the
/// command as it stands when the command is sent, so it signs what it is shown; or a trigger delivered with its proof, signed
/// by an origin elsewhere over a hash it was given, which the writer holds to the command it is carried by. The private key
/// stays with the origin: the engine is given a signer's public key only, and a delivered trigger carries none.
#[derive(Debug, Clone)]
pub enum Origination {
    /// The origin signs the command's hash when it is sent.
    Signs(Arc<Signer>),
    /// A trigger signed elsewhere, as it arrived.
    Delivered(Box<Received>),
    /// A trigger no key signs, started by the wall's own writer because a kind of trigger caused it (`crate::timed`). Only the
    /// writer makes one: `Initiated` has no maker outside this crate.
    Initiated(Box<Initiated>),
    /// A trigger signed over the exact bytes of the developer's JSON body (ADR 0004, ADR 0005): the body is the record of the act, and
    /// the engine translates it once into the command it runs (`crate::body`). The claim signs the body's hash (`Written::hash`), not
    /// the command's, so what was signed is what the developer sent.
    Written(Box<Written>),
}

impl From<Initiated> for Origination {
    fn from(initiated: Initiated) -> Self {
        Self::Initiated(Box::new(initiated))
    }
}

impl From<Signer> for Origination {
    fn from(signer: Signer) -> Self {
        Self::Signs(Arc::new(signer))
    }
}

impl From<Received> for Origination {
    fn from(received: Received) -> Self {
        Self::Delivered(Box::new(received))
    }
}

impl Origination {
    /// The wall the command's trigger names: the signer's, or the delivered claim's.
    pub(super) fn wall(&self) -> Uuid {
        match self {
            Self::Signs(signer) => signer.wall(),
            Self::Delivered(received) => received.claim().wall(),
            Self::Initiated(initiated) => initiated.wall,
            Self::Written(written) => written.received.claim().wall(),
        }
    }

    /// The typed engine operation identity the command's trigger carries, or none when it names no key.
    ///
    /// # Errors
    /// The trigger unit's refusal of the custom key's text.
    pub(super) fn operation_key(&self) -> Result<Option<OperationKey>, TriggerRefusal> {
        match self {
            Self::Signs(signer) => signer.operation_key(),
            Self::Delivered(received) => received.operation_key(),
            Self::Initiated(initiated) => initiated.operation_key().map(Some),
            Self::Written(written) => written.received().operation_key(),
        }
    }
}
