//! The names of a secret's table.

use super::secret::Secret;
use sea_query::Iden;

/// A secret's table and its two columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretColumn {
    /// The secret's table itself.
    Table(Secret),
    /// The product the secret is of: one row for each product.
    Product,
    /// The secret's 32 bytes.
    Bytes(Secret),
}

impl Iden for SecretColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table(Secret::Seed) => store::table::Unsealed::SealerSeeds.name(),
            Self::Table(Secret::Password) => store::table::Unsealed::ProductLogins.name(),
            Self::Product => "product",
            Self::Bytes(Secret::Seed) => "seed",
            Self::Bytes(Secret::Password) => "password",
        }
    }
}
