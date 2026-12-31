//! A claim that arrived with its proof.

use super::custom::Custom;
use super::named::Named;
use super::operation_key::OperationKey;
use super::proof::Proof;
use super::said::Claim;
use crate::refusal::Refusal;
use base::id::Uuid;

/// A claim and its proof, not yet proven: what arrives from an origin. Made only by its claim, signed (`Claim::sign`) or
/// delivered with its proof's bytes (`Received::restored`), so no proof stands apart from the claim it came with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Received {
    pub(super) claim: Claim,
    pub(super) proof: Proof,
}

impl Received {
    /// A claim of `origin` as it arrived from its origin or was read back from a stored command or row, each id given by its
    /// name, with the key its proof names and the proof's outside bytes: the one door of a delivery, beside `Claim::sign`. The
    /// claim stands only with its proof; nothing is proven here, `verify` proves it. Any origin is taken: a `Received` reaches a
    /// `Proven` only through `verified` (`verify`, `Checked::verify`), which holds the origin to the key its proof names; a row
    /// read back (`Row::stored`, `Row::checked`) gives a `Trigger<Read>`, which hands no `Proven` out (`Trigger::proven` is a
    /// lent trigger's).
    ///
    /// # Errors
    /// `CustomKeyLength`, `CustomKeyBlank` or `TextHoldsNul`, as `Custom` checks the key; `ProofNotSixtyFourBytes` when the
    /// proof is not 64 bytes.
    pub fn restored(origin: Uuid, named: impl Fn(Named) -> Uuid, payload: [u8; 32], custom: Custom, key: Uuid, signature: &[u8]) -> Result<Self, Refusal> {
        Ok(Self { claim: Claim::made(origin, named, payload, custom)?, proof: Proof::parse(key, signature)? })
    }

    /// The claim and its proof, apart: a stored row's.
    pub(crate) fn parts(self) -> (Claim, Proof) {
        (self.claim, self.proof)
    }

    /// The claim.
    #[must_use]
    pub const fn claim(&self) -> &Claim {
        &self.claim
    }

    /// The proof.
    #[must_use]
    pub const fn proof(&self) -> &Proof {
        &self.proof
    }

    /// The typed engine operation identity the claim carries, or none when it names no key.
    ///
    /// # Errors
    /// As `Claim::operation_key`.
    pub fn operation_key(&self) -> Result<Option<OperationKey>, Refusal> {
        self.claim.operation_key()
    }
}
