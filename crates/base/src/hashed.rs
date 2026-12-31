//! The bytes that are hashed: the one function that gives bytes to a hash or a keyed hash, and the one plain SHA-256 made with it.
//! No other code hands bytes to a hasher.

use sha2::digest::Update;
use sha2::{Digest, Sha256};

/// Gives `parts` to `hash`, a hash or a keyed hash its caller started: each part's own bytes in the order given, with nothing put
/// before, between or after them. A caller whose parts differ in length says so in a part of its own (`Field`'s length).
pub fn feed(hash: &mut impl Update, parts: &[&[u8]]) {
    for part in parts {
        Update::update(hash, part);
    }
}

/// The SHA-256 of `parts`, one after another.
#[must_use]
pub fn digest(parts: &[&[u8]]) -> [u8; 32] {
    let mut hash = Sha256::new();
    feed(&mut hash, parts);
    hash.finalize().into()
}
