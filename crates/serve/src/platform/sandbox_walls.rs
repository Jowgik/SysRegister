//! The read of a product's sandboxes.

use super::sandbox_held::SandboxHeld;
use crate::Front;
use base::id::Uuid;
use contract::attributes::PRODUCT;
use contract::refusal::Refusal;

impl Front {
    /// The sandboxes the platform wall states for `product`, in the order of their units' ids, a removed member's among them: the one read
    /// of them.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts; as `SandboxHeld::of`.
    pub(crate) async fn sandboxes(&self, product: Uuid) -> Result<Vec<SandboxHeld>, Refusal> {
        let mut held = Vec::new();
        for unit in self.units_stating(PRODUCT, product).await? {
            held.extend(SandboxHeld::of(unit, &self.platform_facts(unit).await?)?);
        }
        Ok(held)
    }

    /// The sandbox wall `developer` is a member of `product` by, when the platform states one (`SandboxHeld::latest_of`).
    ///
    /// # Errors
    /// As `sandboxes`.
    pub(crate) async fn sandbox_wall_of(&self, product: Uuid, developer: Uuid) -> Result<Option<Uuid>, Refusal> {
        Ok(SandboxHeld::latest_of(&self.sandboxes(product).await?, developer))
    }

    /// The sandbox walls the platform wall states for `product`, one for each developer's sandbox.
    ///
    /// # Errors
    /// As `sandboxes`.
    pub(crate) async fn sandbox_walls(&self, product: Uuid) -> Result<Vec<Uuid>, Refusal> {
        Ok(self.sandboxes(product).await?.iter().map(SandboxHeld::wall).collect())
    }
}
