//! The developer who orders an end, read from the order's body.

use super::delete_bodies::DeleteBody;
use super::key_bodies::EndKeyBody;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire;

impl EndKeyBody {
    /// The developer who orders the end of a key, from the body.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of the id.
    pub fn developer(body: &[u8]) -> Result<Uuid, Refusal> {
        let parsed: Self = wire::json(body)?;
        Ok(id::parse(&parsed.developer)?)
    }
}

impl DeleteBody {
    /// The developer who orders the product's delete, from the body.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of the id.
    pub fn developer(body: &[u8]) -> Result<Uuid, Refusal> {
        let parsed: Self = wire::json(body)?;
        Ok(id::parse(&parsed.developer)?)
    }
}
