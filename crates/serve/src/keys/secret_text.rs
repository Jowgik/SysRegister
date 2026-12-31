//! The writing of a secret as its text.

use super::kind::SECRET_PREFIX;
use super::secret::{ID_BYTES, Secret};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::secret;
use zeroize::Zeroizing;

/// The bytes of a secret's text: its seed and its three ids. All are held at once, so no copy of the seed is left behind by a buffer
/// that grew.
const WHOLE: usize = secret::BYTES + 3 * ID_BYTES;

impl Secret {
    /// The secret as text, wiped when it is dropped.
    #[must_use]
    pub fn shown(&self) -> Zeroizing<String> {
        let mut bytes = Zeroizing::new(Vec::with_capacity(WHOLE));
        bytes.extend_from_slice(self.seed.as_slice());
        for held in [self.wall, self.origin, self.key] {
            bytes.extend_from_slice(held.as_bytes());
        }
        let mut text = Zeroizing::new(String::from(SECRET_PREFIX));
        URL_SAFE_NO_PAD.encode_string(bytes.as_slice(), &mut text);
        text
    }
}
