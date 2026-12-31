//! The developer who orders an end, read from the order's body.

use super::delete_bodies::DeleteBody;
use super::key_bodies::EndKeyBody;
use base::id::{self, Uuid};
use contract::refusal::Refusal;

impl EndKeyBody {
    /// The developer who orders the end of a key, from the body.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id.
    pub fn ordered_by(&self) -> Result<Uuid, Refusal> {
        Ok(id::parse(&self.developer)?)
    }
}

impl DeleteBody {
    /// The developer who orders the product's delete, from the body.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id.
    pub fn ordered_by(&self) -> Result<Uuid, Refusal> {
        Ok(id::parse(&self.developer)?)
    }
}
