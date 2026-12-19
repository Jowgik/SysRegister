//! The name a sealer's public key is published under.

use base::id::Uuid;

/// The key name the sealer's public key of `wall` is published under: the one home of the name, which the SDKs read.
#[must_use]
pub fn name(wall: Uuid) -> String {
    format!("sealers/{}", wall.hyphenated())
}
