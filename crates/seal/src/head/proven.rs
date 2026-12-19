//! The check of a head's signature.

use super::signed::SignedHead;
use crate::publish::Published;
use crate::refusal::Refusal;
use base::id::Uuid;
use ed25519_dalek::{Signature, VerifyingKey};

impl SignedHead {
    /// The head as a published one, once its signature is the sealer's over its wall, number and head.
    ///
    /// # Errors
    /// `HeadSignatureRefused` when it is not.
    pub fn published(&self, key: &VerifyingKey) -> Result<Published, Refusal> {
        key.verify_strict(&self.head.message(), &Signature::from_bytes(&self.signature))
            .map_err(|_unsigned| Refusal::HeadSignatureRefused)?;
        Ok(Published::proven(&self.head))
    }

    /// The head as the store answered a read of `wall` at `number`, once it is that wall's, at that number, and the sealer's signature
    /// over it holds: a store that answers with another wall's head or another number's is refused, never shown as the one asked for.
    ///
    /// # Errors
    /// `OfAnotherWall` when the head is of another wall; `HeadOfAnotherNumber` when it is at another number; `HeadSignatureRefused`
    /// when the signature is not the sealer's.
    pub fn held_at(&self, wall: Uuid, number: i64, key: &VerifyingKey) -> Result<Published, Refusal> {
        if self.head.wall != wall {
            return Err(Refusal::OfAnotherWall);
        }
        if self.head.sequence != number {
            return Err(Refusal::HeadOfAnotherNumber);
        }
        self.published(key)
    }
}
