//! The walls of a product, those of its removed members apart.

use super::standing::Standing;
use super::standings::stand;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The walls of a product: its project wall, its live wall and the sandbox wall of each member, which stand as the product stands; and the
/// sandbox wall of each member removed, which stays closed however the product stands.
#[derive(Debug)]
pub struct ProductWalls {
    pub(super) held: Vec<Uuid>,
    pub(super) removed: Vec<Uuid>,
}

impl ProductWalls {
    /// Every wall of the product.
    pub(super) fn every(&self) -> Vec<Uuid> {
        self.held.iter().chain(&self.removed).copied().collect()
    }

    /// Each wall in `standings` as the product stands, `standing`; a removed member's closed.
    pub(super) fn stand(&self, standings: &mut BTreeMap<Uuid, Standing>, standing: &Standing) {
        stand(standings, &self.held, standing.clone());
        stand(standings, &self.removed, Standing::Closed);
    }
}
