//! The walls of a product whose delete ends their keys.

use super::seat::Seat;
use super::whole::Keeper;
use crate::Opened;

/// The walls of a product whose delete ends their keys (ADR 0011), made only by `Front::closing`, which refuses a product with a wall the
/// keeper did not found before any act (founder, 2026-12-15: "A."): so every wall it holds is one the keeper signs on.
#[derive(Debug)]
pub enum Closing {
    /// The product was recorded without a wall: no key is ended.
    Wallless,
    /// Every wall of the product, each with the keeper's seat on it.
    Seated {
        /// The product's keeper.
        keeper: Keeper,
        /// Each wall, open, and the keeper's seat on it.
        seats: Vec<(Opened, Seat)>,
    },
}
