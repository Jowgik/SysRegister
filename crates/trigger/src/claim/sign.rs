//! The signing of a claim by its origin.

use super::proof::Proof;
use super::received::Received;
use super::said::Claim;
use crate::key::OriginKey;
use crate::refusal::Refusal;

impl Claim {
    /// The origin signs its claim with one of its keys.
    ///
    /// # Errors
    /// `KeyOfAnotherOrigin` when the key is another origin's; a refusal of the abstract unit when the message cannot be made.
    pub fn sign(self, key: &OriginKey) -> Result<Received, Refusal> {
        if key.origin() != self.origin {
            return Err(Refusal::KeyOfAnotherOrigin);
        }
        let message = self.message(key.id())?;
        let signature = key.sign(&message);
        Ok(Received { claim: self, proof: Proof { key: key.id(), signature } })
    }
}
