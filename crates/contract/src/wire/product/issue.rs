//! Says whose id a product is started under.

use base::id::Uuid;

/// Whose id a product is started under: issued by this engine, or carried from the platform wall that issued it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    /// The engine issues the product's id.
    Here,
    /// The platform wall issued it, and this engine starts the product under it.
    Carried(Uuid),
}
