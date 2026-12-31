//! A public key's form in a stored command's bytes.

use super::key_named::KeyNamed;
use super::length::KEY_BYTES;
use super::public_key::PublicKey;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A public key as a stored command holds it: its origin, its id, its agent, then its 32 bytes.
impl Part for PublicKey {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.origin);
        put.id(self.id);
        put.id(self.agent);
        put.extend_from_slice(&self.bytes());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (origin, id, agent) = (take.id()?, take.id()?, take.id()?);
        let bytes = take.fixed::<KEY_BYTES>()?;
        let named = |name: &KeyNamed| match name {
            KeyNamed::Origin => origin,
            KeyNamed::Id => id,
            KeyNamed::Agent => agent,
        };
        Self::parse(named, &bytes)
    }
}
