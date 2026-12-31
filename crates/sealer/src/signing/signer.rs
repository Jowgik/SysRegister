//! The holder of the signing key.

use base::id::Uuid;
use ed25519_dalek::{Signer, SigningKey};
use seal::head::{Head, SignedHead};
use seal::refusal::Refusal;
use zeroize::Zeroize;

/// The sealer of every wall its host holds: a signing key with one owner, this sealer, which wipes itself when it is dropped
/// (`SigningKey` zeroizes on drop, ed25519-dalek's `zeroize` feature). It is not `Clone`, and it names no wall: a head carries
/// its own wall and the signature binds it, so the sealer signs every head it is handed, and the verifier refuses a publication
/// of another wall (`Chain::walk`, `OfAnotherWall`), never reading it as this wall's. `Debug` shows no byte of the key.
#[derive(Debug)]
pub struct Sealer {
    wall: Uuid,
    pub(super) key: SigningKey,
}

/// The signing key `seed` makes, 32 bytes the sealer's host keeps and the engine is never given. The copy of the seed is wiped
/// once the key is made; the host's own copy is the host's.
#[must_use]
pub fn key_of_seed(mut seed: [u8; 32]) -> SigningKey {
    let key = SigningKey::from_bytes(&seed);
    seed.zeroize();
    key
}

/// `head`, signed. The signature binds the head's own wall, so the key signs the head it is handed.
///
/// # Errors
/// The sealer refuses nothing: the refusal of a publication of another wall is the verifier's (`Chain::walk`).
pub fn sign(key: &SigningKey, head: &Head) -> Result<SignedHead, Refusal> {
    Ok(SignedHead::signed(head.clone(), key.sign(&head.message()).to_bytes()))
}

impl Sealer {
    /// The sealer of `wall`, its key made from `seed` as `key_of_seed` makes it.
    #[must_use]
    pub fn for_wall(wall: Uuid, seed: [u8; 32]) -> Self {
        Self { wall, key: key_of_seed(seed) }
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

    /// `head`, signed as `sign` signs it.
    ///
    /// # Errors
    /// As `sign`.
    pub fn sign(&self, head: &Head) -> Result<SignedHead, Refusal> {
        sign(&self.key, head)
    }
}
