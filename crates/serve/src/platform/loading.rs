//! The loading of the standings from the platform wall's record.

use super::standing::Standing;
use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::attributes::{ORGANIZATION, PROJECT_WALL};
use contract::refusal::Refusal;
use engine::read::Read;
use record::fact::FactRow;
use std::collections::{BTreeMap, BTreeSet};
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Front {
    /// The standing of every wall a product states, read from the platform wall's record: each product that states a project wall, with
    /// its live and sandbox walls (`product_walls`), a removed member's closed. Every product with a wall states its project wall: `founded_product` states it, and
    /// `add_live` and `add_member` refuse a product that does not. A Keeper unit states a project wall and no organization; it is no
    /// product, and is passed.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts; as `Standing::of`.
    pub(crate) async fn standings_loaded(&self) -> Result<BTreeMap<Uuid, Standing>, Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Attribute, Cell::Id(PROJECT_WALL));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        let units: BTreeSet<Uuid> = rows.iter().map(FactRow::unit).collect();
        let mut standings = BTreeMap::new();
        for unit in units {
            let facts = self.platform_facts(unit).await?;
            match Stated::of(&facts, ORGANIZATION) {
                Stated::Value(_organization) => self.product_walls(unit, &facts).await?.stand(&mut standings, &Standing::of(&facts)?),
                Stated::Unstated => {}
            }
        }
        Ok(standings)
    }
}
