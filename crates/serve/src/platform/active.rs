//! The check that a product to be added to is active.

use super::standing::Standing;
use crate::Front;
use base::fact::FactValue;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;

impl Front {
    /// The current facts of `product` when it is active: the one check of the routes that add to a product (ADR 0011: nothing is added to
    /// a product closing or closed; ADR 0017: nor to one its owner stopped). The caller holds `carried`, which the delete and the stop hold
    /// too, so each is judged before or after it.
    ///
    /// # Errors
    /// `ProductUnknown`; `ProductStopped` for a product stopped; `ProductNotActive` for one closing or closed; as `Standing::of`.
    pub(crate) async fn active_product(&self, product: Uuid) -> Result<BTreeMap<Uuid, FactValue>, Refusal> {
        let facts = self.platform_facts(product).await?;
        match Standing::of(&facts)? {
            Standing::Active => Ok(facts),
            Standing::Stopped => Err(Refusal::ProductStopped),
            Standing::Closing | Standing::Closed => Err(Refusal::ProductNotActive),
        }
    }
}
