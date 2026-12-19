//! The proving of a claim against its origin's keys.

use super::received::Received;
use super::signature::Signature;
use crate::key::{HeldKey, KeySet};
use crate::proven::Proven;
use crate::refusal::Refusal;
use base::fact::Facts;

impl Received {
    /// The one key the proof names, among the keys given: an origin's own.
    pub(super) fn key<'k>(&self, keys: &'k KeySet) -> Result<&'k HeldKey, Refusal> {
        let named = keys.named(self.proof.key)?;
        if named.origin() == self.claim.origin { Ok(named) } else { Err(Refusal::KeyOfAnotherOrigin) }
    }

    /// Prove the claim under the origin's public keys of the writer's wall at the writer's time: the key it names must be
    /// found, be the origin's own and be valid at that time, the proof must be the proof of every field under it, the wall
    /// among them, and the wall it signed must be the wall the keys prove for (`KeySet::wall`, the one source of it). The proven claim it gives is stamped with that time and holds
    /// `facts`, each checked against its declaration; its act makes the trigger from it and its transaction.
    ///
    /// # Errors
    /// `KeyUnknown`, `KeyOfAnotherOrigin`, `KeyNotYetValid`, `KeyEnded`, `AgentOfAnotherKey` (the claim names another agent than the key's) or `ProofDoesNotMatch`; `ClaimOfAnotherWall` when
    /// a proven claim names another wall than the keys'; `FactAttributeRepeated`; a refusal of the abstract unit when a
    /// leaf cannot be made.
    pub fn verify(self, keys: &KeySet, at: i64, facts: Facts) -> Result<Proven, Refusal> {
        self.verified(keys, at, facts, Signature::Unchecked)
    }

    pub(super) fn verified(self, keys: &KeySet, at: i64, facts: Facts, signature: Signature) -> Result<Proven, Refusal> {
        let key = self.key(keys)?;
        key.valid_at(at)?;
        if key.agent() != self.claim.agent {
            return Err(Refusal::AgentOfAnotherKey);
        }
        match signature {
            Signature::CheckedUnder(under) if under == key.bytes() => {}
            // The signature's own refusal under the same key stands at the signature's step, after the key's time and agent.
            Signature::RefusedUnder(under, refusal) if under == key.bytes() => return Err(refusal),
            // Another key now, or none found where the claim arrived (the writer's keys are the later ones and found it above):
            // the signature is checked under the key the writer holds.
            Signature::CheckedUnder(_) | Signature::RefusedUnder(..) | Signature::Unkeyed(_) | Signature::Unchecked => {
                let message = self.claim.message(self.proof.key)?;
                key.verify(&message, &self.proof.signature)?;
            }
        }
        if self.claim.wall != keys.wall() {
            return Err(Refusal::ClaimOfAnotherWall);
        }
        Proven::of(self.claim, self.proof, at, facts)
    }
}
