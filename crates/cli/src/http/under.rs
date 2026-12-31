//! What a front's walls are reached under.

use base::id::Uuid;

/// What the walls of one front are reached under: every wall of a product under that product (contract 28), and a wall no product states,
/// which an operator founded alone, by itself, the only path the front serves it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Under {
    /// The product whose walls they are.
    Product(Uuid),
    /// No product.
    Alone,
}
