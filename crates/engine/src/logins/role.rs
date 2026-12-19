//! The name of a product's login.

use base::id::Uuid;

/// The name of the product's login.
#[must_use]
pub fn role(product: Uuid) -> String {
    format!("p{}", product.simple())
}
