//! The admission of a write by where its wall stands.

use super::standing::Standing;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;

/// A write to `wall` admitted by `standings`: a wall of an active product, or a wall no product states (the platform wall's own, a wall
/// founded alone).
///
/// # Errors
/// `ProductStopped` for a wall of a product its owner stopped; `ProductNotActive` for a wall of a product closing or closed, and for the
/// sandbox wall of a member removed.
pub(crate) fn admit(standings: &BTreeMap<Uuid, Standing>, wall: Uuid) -> Result<(), Refusal> {
    match standings.get(&wall) {
        None | Some(Standing::Active) => Ok(()),
        Some(Standing::Stopped) => Err(Refusal::ProductStopped),
        Some(Standing::Closing | Standing::Closed) => Err(Refusal::ProductNotActive),
    }
}
