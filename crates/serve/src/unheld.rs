//! The anchor of a product proven without its head store.

use crate::sealing;
use engine::walls::{Anchor, NoHeads};
use std::sync::Arc;
use zeroize::Zeroizing;

/// An anchor over no heads, under the key the product's sealer seed makes: the gate's proof reads the record's rows, never its heads, so
/// a paused product is proven without its sealer or its head store (`control::prove`).
#[must_use]
pub fn unheld(seed: &Zeroizing<[u8; 32]>) -> Anchor {
    Anchor::new(Arc::new(NoHeads::OfAReplay), sealing::sealer_of(seed).verifying_key())
}
