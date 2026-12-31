//! Who orders a product's stop, restore, delete or definitions rollback (ADR 0017, points 1 and 3: "by the owner or an admin").

use super::standing::Standing;
use crate::Front;
use base::fact::FactValue;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;

/// Who orders a product's stop, restore, delete or definitions rollback: its organization's owner, or the platform's administration,
/// which holds admin privilege over every organization (design.md section 8: "Jowgik holds admin privilege over every organization").
#[derive(Debug)]
pub enum Orderer {
    /// The developer the body names, proven the owner of the product's organization before any act (`owned_product`).
    Owner(Uuid),
    /// An administrator of the platform, named by their own id, and why they order: an admin's order or a policy violation (ADR 0017,
    /// point 1). No owner is read: the administration orders on any product.
    Administration {
        /// The administrator, as the body the portal signed names them.
        admin: Uuid,
        /// The agent the portal's proof on the platform wall was proven of (`portal_proven`).
        agent: Uuid,
        /// Why they order, as the body states it: never blank.
        reason: String,
    },
    /// The platform's administration by an admin console older than the body's `admin`, which names no administrator: read while a
    /// deploy replaces that console, and recorded as an order that named none, never under a stand-in.
    AdministrationUnnamed {
        /// The agent the portal's proof on the platform wall was proven of (`portal_proven`).
        agent: Uuid,
        /// Why it orders, as the body states it: never blank.
        reason: String,
    },
}

impl Orderer {
    /// Who orders, as each act made on the order names them in its reason.
    pub(super) fn words(&self) -> String {
        match self {
            Self::Owner(developer) => format!("its organization's owner, the developer {developer}"),
            Self::Administration { admin, agent, reason } => format!("the platform's administration, the administrator {admin}, signed by the agent {agent}, for: {reason}"),
            Self::AdministrationUnnamed { agent, reason } => format!("the platform's administration, which named no administrator, signed by the agent {agent}, for: {reason}"),
        }
    }
}

impl Front {
    /// The product `product`'s current facts and where it stands, read for an order of `orderer`: an owner is proven a started developer
    /// who owns its organization (`owned_product`); the administration is held to nothing more than the proof it came with. The caller holds
    /// the write side of `carried`.
    ///
    /// # Errors
    /// As `started_developer` and `owned_product` for an owner; `ProductUnknown` and as `Standing::of` for the administration.
    pub(super) async fn ordered_product(&self, product: Uuid, orderer: &Orderer) -> Result<OrderedProduct, Refusal> {
        match orderer {
            Orderer::Owner(developer) => {
                self.started_developer(*developer).await?;
                let owned = self.owned_product(product, *developer).await?;
                Ok(OrderedProduct { facts: owned.facts, standing: owned.standing })
            }
            Orderer::Administration { .. } | Orderer::AdministrationUnnamed { .. } => {
                let facts = self.platform_facts(product).await?;
                let standing = Standing::of(&facts)?;
                Ok(OrderedProduct { facts, standing })
            }
        }
    }
}

/// A product read for an order (`Front::ordered_product`).
#[derive(Debug)]
pub struct OrderedProduct {
    /// Its current facts.
    pub(super) facts: BTreeMap<Uuid, FactValue>,
    /// Where it stands.
    pub(super) standing: Standing,
}
