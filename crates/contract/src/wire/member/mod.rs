//! Is the developer who joins a product, read.

pub mod body;
mod parsing;

use crate::wire::wall_founding::WallFounding;
use base::id::Uuid;

/// `POST /v1/platform/products/{product}/members`: the developer who joins and their sandbox wall's founding.
#[derive(Debug)]
pub struct Member {
    /// The developer who joins.
    developer: Uuid,
    /// Their sandbox wall.
    sandbox: WallFounding,
}

impl Member {
    /// The developer who joins.
    #[must_use]
    pub const fn developer(&self) -> Uuid {
        self.developer
    }

    /// Their sandbox wall's founding, given up to be founded.
    #[must_use]
    pub fn into_sandbox(self) -> WallFounding {
        self.sandbox
    }
}
