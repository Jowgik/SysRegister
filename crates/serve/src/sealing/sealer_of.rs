//! The sealer a seed makes.

use base::id::Uuid;
use sealer::signing::Sealer;
use zeroize::Zeroizing;

/// The sealer `seed` makes: the key never leaves the sealer, which wipes it when it is dropped.
#[must_use]
pub fn sealer_of(seed: &Zeroizing<[u8; 32]>) -> Sealer {
    Sealer::for_wall(Uuid::nil(), **seed)
}
