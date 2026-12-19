//! The holder of the signing key.

use base::id::Uuid;
use ed25519_dalek::{Signer, SigningKey};
use seal::head::{Head, SignedHead};
use seal::refusal::Refusal;
use zeroize::Zeroize;

/// The sealer: a signing key with one owner, the sealer, which wipes itself when the sealer is dropped (`SigningKey`
/// zeroizes on drop, ed25519-dalek's `zeroize` feature). The sealer is not `Clone`. The wall `for_wall` names is kept for the
/// caller (`wall`); a head carries its own wall and the signature binds it, so the sealer signs every head it is handed, and
/// the verifier refuses a publication of another wall (`Chain::walk`, `OfAnotherWall`), never reading it as this wall's.
#[derive(Debug)]
pub struct Sealer {
    wall: Uuid,
    key: SigningKey,
}

impl Sealer {
    /// The sealer of `wall`, whose key is made from `seed`, 32 bytes the sealer's host keeps and the engine is never given.
    /// This copy of the seed is wiped once the key is made; the host's own copy is the host's.
    #[must_use]
    pub fn for_wall(wall: Uuid, mut seed: [u8; 32]) -> Self {
        let key = SigningKey::from_bytes(&seed);
        seed.zeroize();
        Self { wall, key }
    }

    /// The wall this sealer was made for.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The public key the verifier checks this sealer's heads against.
    #[must_use]
    pub fn key(&self) -> ed25519_dalek::VerifyingKey {
        self.key.verifying_key()
    }

    /// `head`, signed. The signature binds the head's own wall, so the sealer signs the head it is handed.
    ///
    /// # Errors
    /// The sealer refuses nothing: the refusal of a publication of another wall is the verifier's (`Chain::walk`).
    pub fn sign(&self, head: &Head) -> Result<SignedHead, Refusal> {
        Ok(SignedHead::signed(head.clone(), self.key.sign(&head.message()).to_bytes()))
    }
}
