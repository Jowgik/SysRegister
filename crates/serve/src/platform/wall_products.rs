//! The read of which product a wall is of.

use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use contract::attributes::{LIVE_WALL, PRODUCT, PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use std::collections::{BTreeMap, BTreeSet};

impl Front {
    /// The products the platform wall states `wall` of, each with its project wall and its live wall as it states them: a product's own
    /// unit states its project and live walls and no product, and a unit of a product (its keeper, a developer's sandbox) states the
    /// product it is of. The platform wall is of no product. The routes give a wall to one product, so the map holds one product or none.
    ///
    /// # Errors
    /// `FactOutsideVersion` for a sandbox that states no product; the refusals of reading the platform wall's facts.
    pub(crate) async fn products_of_wall(&self, wall: Uuid) -> Result<BTreeMap<Uuid, Vec<Uuid>>, Refusal> {
        let mut products = BTreeMap::new();
        if wall == self.platform.wall() {
            return Ok(products);
        }
        let mut named = BTreeSet::new();
        // A sandbox is never a product: the product is the one it states.
        for unit in self.units_stating(SANDBOX_WALL, wall).await? {
            let product = Stated::of(&self.platform_facts(unit).await?, PRODUCT).id()?.ok_or(Refusal::FactOutsideVersion)?;
            let _new = named.insert(product);
        }
        for attribute in [PROJECT_WALL, LIVE_WALL] {
            for unit in self.units_stating(attribute, wall).await? {
                let product = match Stated::of(&self.platform_facts(unit).await?, PRODUCT).id()? {
                    Some(of) => of,
                    None => unit,
                };
                let _new = named.insert(product);
            }
        }
        for product in named {
            let facts = self.platform_facts(product).await?;
            let mut walls = Vec::new();
            for attribute in [PROJECT_WALL, LIVE_WALL] {
                if let Some(stated) = Stated::of(&facts, attribute).id()? {
                    walls.push(stated);
                }
            }
            let _none = products.insert(product, walls);
        }
        Ok(products)
    }
}
