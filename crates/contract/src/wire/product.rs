//! Is the product a developer makes, read.

pub mod body;
pub mod founded;
pub mod issue;
mod parsing;
pub mod walls;

use crate::wire::product::walls::Walls;
use base::id::Uuid;

/// `POST /v1/platform/products`: the developer, their organization, the product's name and its three walls' foundings.
#[derive(Debug)]
pub struct Product {
    /// The developer who makes it.
    developer: Uuid,
    /// The organization that holds it.
    organization: Uuid,
    /// Its name.
    name: String,
    /// Whether it is recorded without a wall or founded with its project wall.
    walls: Walls,
}

impl Product {
    /// The developer who makes it.
    #[must_use]
    pub const fn developer(&self) -> Uuid {
        self.developer
    }

    /// The organization that holds it.
    #[must_use]
    pub const fn organization(&self) -> Uuid {
        self.organization
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the product is recorded without a wall or founded with its project wall, given up.
    #[must_use]
    pub fn into_walls(self) -> Walls {
        self.walls
    }
}
