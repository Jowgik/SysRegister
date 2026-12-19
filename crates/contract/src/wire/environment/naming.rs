//! Names a key by its environment.

use crate::refusal::Refusal;
use crate::wire::environment::Environment;
use base::id::Uuid;

impl Environment {
    /// A key's name: its environment's prefix and 24 base32 letters (RFC 4648 section 7) of the key id's last 120 bits, the random ones
    /// of a version 7 id (ADR 0005 section 4). The name shows the environment; the wall is the isolation.
    ///
    /// # Errors
    /// `KeyNameUnmade`, which five bits never give.
    pub fn key_name(&self, key: Uuid) -> Result<String, Refusal> {
        let mut name = String::from(self.key_prefix());
        let bits = key.as_u128();
        for shift in (0..120_u32).step_by(5).rev() {
            let letter = u32::try_from(bits.checked_shr(shift).ok_or(Refusal::KeyNameUnmade)? & 31).map_err(|_five_bits_fit| Refusal::KeyNameUnmade)?;
            name.push(char::from_digit(letter, 32).ok_or(Refusal::KeyNameUnmade)?);
        }
        Ok(name)
    }
}
