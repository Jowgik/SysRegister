//! Is a personal value opened, its plaintext wiped when dropped.

mod decoding;

use crate::keys::identity::ValueId;
use std::fmt;
use zeroize::Zeroizing;

/// A personal value opened: the value it is the plaintext of and the plaintext, wiped when dropped. Debug never shows the plaintext.
pub struct Opened {
    value: ValueId,
    plain: Zeroizing<Vec<u8>>,
}

impl Opened {
    /// `plain`, the plaintext of `value`.
    pub(super) fn of(value: ValueId, plain: Zeroizing<Vec<u8>>) -> Self {
        Self { value, plain }
    }

    /// The value this is the plaintext of.
    #[must_use]
    pub fn value(&self) -> &ValueId {
        &self.value
    }

    /// The plaintext bytes.
    #[must_use]
    pub fn plain(&self) -> &[u8] {
        self.plain.as_slice()
    }
}

impl fmt::Debug for Opened {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Opened").field("value", &self.value).field("plain", &"redacted").finish()
    }
}
