//! Whether a held key still stands.

use trigger::key::{HeldKey, KeyEnd};

/// Whether a key a wall holds still stands.
pub(super) fn stands(held: &HeldKey) -> bool {
    match held.validity().end() {
        KeyEnd::Open => true,
        KeyEnd::Ended(_at) => false,
    }
}
