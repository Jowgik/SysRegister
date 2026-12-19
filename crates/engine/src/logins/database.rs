//! One of a product's databases.

use super::role::role;
use base::id::Uuid;

/// One of a product's three databases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Database {
    /// The sandbox walls.
    Sandbox,
    /// The live walls.
    Live,
    /// The walls' keys.
    Keys,
}

impl Database {
    /// The database's name on the server: the one home of how a product's databases are named.
    #[must_use]
    pub fn name(&self, product: Uuid) -> String {
        let kind = match self {
            Self::Sandbox => "sandbox",
            Self::Live => "live",
            Self::Keys => "keys",
        };
        format!("{}_{kind}", role(product))
    }
}
