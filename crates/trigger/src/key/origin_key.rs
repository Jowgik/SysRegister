//! An origin's private key.

use super::key_named::KeyNamed;
use super::length::KEY_BYTES;
use super::public_key::PublicKey;
use crate::refusal::Refusal;
use base::id::Uuid;
use ed25519_dalek::{Signer, SigningKey};
use std::fmt;

/// An origin's private key: the origin's side of the proof, which the engine never holds. The secret is a private field with
/// no getter and no `Debug` that prints it; it is used only by `sign`, and nothing of the store or the engine can take it. The
/// key has one owner: it is not `Clone`, a signer takes it by move (`Signer::new`), and its secret is wiped when that owner
/// leaves scope (`SigningKey` zeroizes itself on drop, ed25519-dalek's `zeroize` feature).
pub struct OriginKey {
    origin: Uuid,
    id: Uuid,
    agent: Uuid,
    secret: SigningKey,
}

impl OriginKey {
    /// A private key from outside bytes naming its secret, its origin and its own id each given by its name (`named`). The
    /// key is made from the caller's bytes by reference, with no copy of them here; the caller's bytes are the caller's.
    ///
    /// # Errors
    /// `SecretNotThirtyTwoBytes` when the secret is not 32 bytes.
    pub fn new(named: impl Fn(&KeyNamed) -> Uuid, secret: &[u8]) -> Result<Self, Refusal> {
        Ok(Self { origin: named(&KeyNamed::Origin), id: named(&KeyNamed::Id), agent: named(&KeyNamed::Agent), secret: Self::signing(secret)? })
    }

    /// The public half's 32 bytes of a secret, from the secret alone: the bytes of a public key depend on no id, so none is
    /// asked (a key made on a developer's machine before any wall issues its agent). The signing key made here is wiped on drop.
    ///
    /// # Errors
    /// `SecretNotThirtyTwoBytes` when the secret is not 32 bytes.
    pub fn public_of(secret: &[u8]) -> Result<[u8; KEY_BYTES], Refusal> {
        Ok(Self::signing(secret)?.verifying_key().to_bytes())
    }

    /// The one parse of a secret's outside bytes into its signing key.
    fn signing(secret: &[u8]) -> Result<SigningKey, Refusal> {
        let bytes = <&[u8; KEY_BYTES]>::try_from(secret).map_err(|_wrong_length| Refusal::SecretNotThirtyTwoBytes)?;
        Ok(SigningKey::from_bytes(bytes))
    }

    /// The origin the key signs for.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.origin
    }

    /// The key's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The agent the key belongs to.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The public key that proves what this key signs: the only part of the key the engine is given.
    #[must_use]
    pub fn public(&self) -> PublicKey {
        PublicKey { origin: self.origin, id: self.id, agent: self.agent, key: self.secret.verifying_key() }
    }

    /// The signature of a message under this key (RFC 8032, section 5.1.6).
    pub(crate) fn sign(&self, message: &[u8; 32]) -> [u8; 64] {
        self.secret.sign(message).to_bytes()
    }
}

impl fmt::Debug for OriginKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OriginKey").field("origin", &self.origin).field("id", &self.id).field("agent", &self.agent).field("secret", &"redacted").finish()
    }
}
