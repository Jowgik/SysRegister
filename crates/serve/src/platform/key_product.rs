//! The read of which product a key is of.

use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use contract::attributes::PRODUCT;
use contract::refusal::Refusal;

impl Front {
    /// The product the Key unit `unit` states.
    ///
    /// # Errors
    /// `ProductUnknown` when it states none; the refusals of reading the facts.
    pub(crate) async fn key_product(&self, unit: Uuid) -> Result<Uuid, Refusal> {
        Stated::of(&self.platform_facts(unit).await?, PRODUCT).id()?.ok_or(Refusal::ProductUnknown)
    }
}
