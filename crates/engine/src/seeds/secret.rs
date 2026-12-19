//! The closed set of secrets kept for a product.

/// A secret the secrets database keeps for a product: 32 bytes, in a table of its own with one row for each product, written once. The set
/// is closed, and both are made, written and read by the same code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Secret {
    /// The seed of the product's sealer.
    Seed,
    /// The password of the product's own login (`crate::logins`).
    Password,
}
