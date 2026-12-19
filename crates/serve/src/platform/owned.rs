//! A product read for an order of its organization's owner.

use super::standing::Standing;
use super::stated::Stated;
use crate::Front;
use base::fact::FactValue;
use base::id::Uuid;
use contract::attributes::ORGANIZATION;
use contract::refusal::Refusal;
use std::collections::BTreeMap;

/// A product whose organization the developer who orders owns: its current facts and where it stands. Made only by
/// `Front::owned_product`, so no order of an owner is carried out on a product whose owner was not proven.
#[derive(Debug)]
pub struct Owned {
    pub(super) facts: BTreeMap<Uuid, FactValue>,
    pub(super) standing: Standing,
}

impl Front {
    /// The product `product` as it stands, when `developer` owns its organization: the one proof of every order of an owner. The caller
    /// holds the write side of `carried`, so what is read here stands until its acts are made.
    ///
    /// # Errors
    /// `ProductUnknown`; `ProductNotOwned` for a developer who is not the owner; as `Standing::of`.
    pub(super) async fn owned_product(&self, product: Uuid, developer: Uuid) -> Result<Owned, Refusal> {
        let facts = self.platform_facts(product).await?;
        let standing = Standing::of(&facts)?;
        let organization = Stated::of(&facts, ORGANIZATION).id()?.ok_or(Refusal::ProductUnknown)?;
        self.owner_proven(organization, developer).await?;
        Ok(Owned { facts, standing })
    }
}
