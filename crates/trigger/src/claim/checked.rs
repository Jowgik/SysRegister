//! The check of a claim's signature where it arrives.

use super::received::Received;
use super::said::Claim;
use super::signature::Signature;
use crate::key::KeySet;
use crate::proven::Proven;
use crate::refusal::Refusal;
use base::fact::Facts;

/// A claim and its proof whose signature was checked where it arrived, with what the check gave (`Signature`): the signature's
/// check is the proof's whole cost, and it does not depend on the wall's state, so it is made where the claim arrives. The writer
/// then holds it to the keys of the wall and the time it decides at (`verify`); a key that is not the same key, by its bytes, is
/// checked again, so no state that moved between the two makes a proof stand, or a refusal stand, that would not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    received: Received,
    signature: Signature,
}

impl Received {
    /// The signature of the claim checked against the key the proof names, among `keys`, with no time and no facts: the part of
    /// `verify` that does not depend on the wall's state and costs the most, done where the claim arrives, in parallel across
    /// callers. The `Checked` it gives holds the claim, its proof and what the check gave (`Signature`): checked or refused
    /// under the key of its bytes, or no key the proof names among `keys`. `Checked::verify` holds it to the key set and the time
    /// the writer decides under, each refusal at its own step of `verify`'s order.
    pub fn checked(self, keys: &KeySet) -> Checked {
        let signature = match self.key(keys) {
            Ok(key) => match self.claim.message(self.proof.key).map_err(Refusal::from).and_then(|message| key.verify(&message, &self.proof.signature)) {
                Ok(()) => Signature::CheckedUnder(key.bytes()),
                Err(refusal) => Signature::RefusedUnder(key.bytes(), refusal),
            },
            Err(refusal) => Signature::Unkeyed(refusal),
        };
        Checked { received: self, signature }
    }
}

impl Checked {
    /// The claim that was checked.
    #[must_use]
    pub const fn claim(&self) -> &Claim {
        self.received.claim()
    }

    /// Prove the claim as `Received::verify` does, the signature not checked again when the key the proof names is, in `keys`, the
    /// key it was checked or refused under.
    ///
    /// # Errors
    /// The refusals of `Received::verify`, the signature's own refusal met where the claim arrived among them, at its step.
    pub fn verify(&self, keys: &KeySet, at: i64, facts: Facts) -> Result<Proven, Refusal> {
        self.received.clone().verified(keys, at, facts, self.signature.clone())
    }
}
