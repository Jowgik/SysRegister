//! An origin's public key.

use super::key_named::KeyNamed;
use super::length::KEY_BYTES;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::leaf::Field;
use ed25519_dalek::VerifyingKey;

/// An origin's public key: what the store holds and the engine proves a trigger with. It holds no secret, so it can be
/// printed, compared and stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    pub(super) origin: Uuid,
    pub(super) id: Uuid,
    pub(super) agent: Uuid,
    pub(super) key: VerifyingKey,
}

impl PublicKey {
    /// A public key from outside bytes (a stored row's, or an origin's registration), its origin and its own id each given by
    /// its name.
    ///
    /// # Errors
    /// `PublicKeyInvalid` when the bytes are not 32 or are not a point of the curve (RFC 8032, section 5.1.3).
    pub fn parse(named: impl Fn(&KeyNamed) -> Uuid,bytes: &[u8]) -> Result<Self, Refusal> {
        let bytes = <[u8; KEY_BYTES]>::try_from(bytes).map_err(|_wrong_length| Refusal::PublicKeyInvalid)?;
        let key = VerifyingKey::from_bytes(&bytes).map_err(|_not_a_point| Refusal::PublicKeyInvalid)?;
        Ok(Self { origin: named(&KeyNamed::Origin), id: named(&KeyNamed::Id), agent: named(&KeyNamed::Agent), key })
    }

    /// The origin the key proves for.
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

    /// The public key's 32 bytes.
    #[must_use]
    pub fn bytes(&self) -> [u8; KEY_BYTES] {
        self.key.to_bytes()
    }

    /// The key as fields of a hash, in their fixed order: its origin, its id, its agent and its bytes. Every field is named,
    /// with no rest pattern, so a field added to the key does not compile until the hash of a command that begins it holds it
    /// (design.md E1: what the act writes is under the signed hash).
    #[must_use]
    pub fn fields(&self) -> [Field<'static>; 4] {
        let Self { origin, id, agent, key } = self;
        [Field::Id(*origin), Field::Id(*id), Field::Id(*agent), Field::Bytes(key.to_bytes().to_vec().into())]
    }
}
