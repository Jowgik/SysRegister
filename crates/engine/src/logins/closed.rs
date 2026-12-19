//! A database that only its owner enters.

use super::database::Database;
use base::id::Uuid;

/// A database that only its owner enters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closed {
    /// One of a product's three, which the host makes.
    Product {
        /// The product.
        product: Uuid,
        /// The database.
        database: Database,
    },
    /// A replay's, which the product's own login makes and takes away.
    Replay {
        /// The replay.
        replay: Uuid,
    },
}

impl Closed {
    /// The database's name on the server.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Product { product, database } => database.name(*product),
            Self::Replay { replay } => format!("replay_{}", replay.simple()),
        }
    }
}
