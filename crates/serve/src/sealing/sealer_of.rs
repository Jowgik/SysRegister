//! The sealer a seed makes.

use sealer::signing::{SigningKey, key_of_seed};
use zeroize::Zeroizing;

/// The sealer `seed` makes, of every wall of the product and naming none: the key never leaves the sealer, which wipes it when it
/// is dropped.
#[must_use]
pub fn sealer_of(seed: &Zeroizing<[u8; 32]>) -> SigningKey {
    key_of_seed(**seed)
}
