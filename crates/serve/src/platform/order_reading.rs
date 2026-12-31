//! The reading of an owner's order and of the administration's from its body.

use super::order_bodies::{AdminOrderBody, OrderBody, RenameBody};
use super::orderer::Orderer;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use engine::refusal::Refusal as EngineRefusal;

impl AdminOrderBody {
    /// The administration's order, from the body, its proof proven of `agent`: the administrator's when the body names one, and the case
    /// of its own for an older console's body, which names none. The reason is held to the engine's one check of a reason, so the order
    /// states one although the act's own words stand around it.
    ///
    /// # Errors
    /// The abstract unit's refusal of the administrator's id; the transaction unit's of the reason (`ReasonBlank`).
    pub fn orderer(self, agent: Uuid) -> Result<Orderer, Refusal> {
        let reason = transaction::stated_reason(&self.reason).map_err(|refused| Refusal::Malformed(EngineRefusal::from(refused)))?;
        match self.admin {
            Some(admin) => Ok(Orderer::Administration { admin: id::parse(&admin)?, agent, reason }),
            None => Ok(Orderer::AdministrationUnnamed { agent, reason }),
        }
    }
}

impl OrderBody {
    /// The developer who orders, from the body.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id.
    pub fn ordered_by(&self) -> Result<Uuid, Refusal> {
        Ok(id::parse(&self.developer)?)
    }
}

impl RenameBody {
    /// The developer who orders and the new name, from the body.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id.
    pub fn order(self) -> Result<(Uuid, String), Refusal> {
        Ok((id::parse(&self.developer)?, self.name))
    }
}
