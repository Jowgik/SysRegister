//! The engine's own key of a project.

use base::id::Uuid;
use contract::secret;
use std::fmt;
use zeroize::Zeroizing;

/// The engine's own key of a project. Its seed is in no `Debug`, no reply and no log, and is wiped when it is dropped.
pub struct Keeper {
    pub(super) product: Uuid,
    pub(super) project: Uuid,
    pub(super) holder: Uuid,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
}

impl fmt::Debug for Keeper {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Keeper").field("product", &self.product).field("project", &self.project).field("holder", &self.holder).finish_non_exhaustive()
    }
}

impl Keeper {
    /// The keeper of `product` the platform wall keeps: its project wall, the developer who holds its keys and its opened seed.
    pub(crate) const fn of(product: Uuid, project: Uuid, holder: Uuid, seed: Zeroizing<[u8; secret::BYTES]>) -> Self {
        Self { product, project, holder, seed }
    }

    /// The product.
    pub(crate) const fn product(&self) -> Uuid {
        self.product
    }

    /// The project wall.
    pub(crate) const fn project(&self) -> Uuid {
        self.project
    }

    /// The developer who holds the product's keys.
    pub(crate) const fn holder(&self) -> Uuid {
        self.holder
    }

    /// The seed, for the one act that states it on the platform wall.
    pub(crate) const fn sealed(&self) -> &Zeroizing<[u8; secret::BYTES]> {
        &self.seed
    }
}
