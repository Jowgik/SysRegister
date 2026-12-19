//! The writing of a secret as its text.

use super::secret::{ID_BYTES, Secret};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::secret;
use zeroize::Zeroizing;

impl Secret {
    /// The secret as text, wiped when it is dropped.
    #[must_use]
    pub fn shown(&self) -> Zeroizing<String> {
        let mut bytes = Zeroizing::new(Vec::with_capacity(secret::BYTES.saturating_add(ID_BYTES.saturating_mul(3))));
        bytes.extend_from_slice(self.seed.as_slice());
        for held in [self.wall, self.origin, self.key] {
            bytes.extend_from_slice(held.as_bytes());
        }
        let mut text = Zeroizing::new(String::from(self.kind.prefix()));
        URL_SAFE_NO_PAD.encode_string(bytes.as_slice(), &mut text);
        text
    }
}
