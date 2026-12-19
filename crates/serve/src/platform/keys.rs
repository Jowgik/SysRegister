//! Where the keys the front made for a product are held.

use base::id::Uuid;

/// Where the keys the front made for a product are held and by whom, as the platform wall states it.
#[derive(Debug, Clone)]
pub struct ProductKeys {
    /// The project wall that holds the keys.
    pub(crate) project: Uuid,
    /// The product's live wall, when it is founded.
    pub(crate) live: Option<Uuid>,
    /// The developer who holds the keys.
    pub(crate) holder: Uuid,
}
