//! The reading of an owner's order from its body.

use super::order_bodies::{OrderBody, RenameBody};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire;

impl OrderBody {
    /// The developer who orders, from the body.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of the id.
    pub fn developer(body: &[u8]) -> Result<Uuid, Refusal> {
        let parsed: Self = wire::json(body)?;
        Ok(id::parse(&parsed.developer)?)
    }
}

impl RenameBody {
    /// The developer who orders and the new name, from the body.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of the id.
    pub fn order(body: &[u8]) -> Result<(Uuid, String), Refusal> {
        let parsed: Self = wire::json(body)?;
        Ok((id::parse(&parsed.developer)?, parsed.name))
    }
}
