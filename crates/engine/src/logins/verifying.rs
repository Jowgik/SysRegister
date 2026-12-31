//! Making a verifier from a password.

use super::typed::typed;
use super::verifier::Verifier;
use crate::refusal::Refusal;
use ::store::tag::TagRefusal;
use base::hashed::{digest, feed};
use base::id::Uuid;
use base::limits::LOGIN_VERIFIER_ROUNDS;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

/// HMAC-SHA-256 of `parts` under `key`.
fn mac(key: &[u8], parts: &[&[u8]]) -> Result<Zeroizing<[u8; 32]>, Refusal> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_unusable| TagRefusal::KeyUnusable)?;
    feed(&mut mac, parts);
    Ok(Zeroizing::new(mac.finalize().into_bytes().into()))
}

impl Verifier {
    /// The verifier of `password` for `product`'s login. Its salt is made from the password's own random bytes, so one password gives one
    /// verifier and an order sent again sends the same statement.
    ///
    /// # Errors
    /// `RowTagKeyUnusable` when the hash takes no key, which SHA-256 does for none.
    pub fn of(product: Uuid, password: &Zeroizing<[u8; 32]>) -> Result<Self, Refusal> {
        let drawn = mac(password.as_slice(), &[b"login salt", product.as_bytes()])?;
        let mut salt = [0_u8; 16];
        for (slot, byte) in salt.iter_mut().zip(drawn.iter()) {
            *slot = *byte;
        }
        let text = typed(password);
        let mut round = mac(text.as_bytes(), &[&salt, &1_u32.to_be_bytes()])?;
        let mut salted = round.clone();
        for _later in 1..LOGIN_VERIFIER_ROUNDS {
            round = mac(text.as_bytes(), &[round.as_slice()])?;
            for (slot, byte) in salted.iter_mut().zip(round.iter()) {
                *slot ^= *byte;
            }
        }
        let client = mac(salted.as_slice(), &[b"Client Key"])?;
        let server = mac(salted.as_slice(), &[b"Server Key"])?;
        Ok(Self { salt, stored: digest(&[client.as_slice()]), server: *server })
    }
}
