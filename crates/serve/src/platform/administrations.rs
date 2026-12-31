//! The starting of the platform administration agent on the walls of products founded before it (ADR 0017; founder, 2026-12-21:
//! "then C").

use super::standing::Standing;
use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::attributes::{ORGANIZATION, PROJECT_WALL};
use contract::refusal::Refusal;
use engine::read::Read;
use record::fact::FactRow;
use std::collections::BTreeSet;
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Front {
    /// Every wall of each product that is not deleted, in use or stopped, holding its platform administration agent, started by the
    /// keeper while the keeper's key stands (`administered`), before the front serves a request; a wall that holds it is left as it is.
    /// A product closing or closed is passed: its keeper's key ended, so no act of it can start one, and it is not restored. A removed
    /// member's sandbox wall stays closed and is passed too. A product recorded without a wall has none to start it on.
    ///
    /// # Errors
    /// The refusals of the reads and of each act; `ProductWallOwnKeyed` for a wall the keeper did not found.
    pub(crate) async fn administrations_started(&self) -> Result<(), Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Attribute, Cell::Id(PROJECT_WALL));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        let units: BTreeSet<Uuid> = rows.iter().map(FactRow::unit).collect();
        for product in units {
            let facts = self.platform_facts(product).await?;
            match Stated::of(&facts, ORGANIZATION) {
                Stated::Value(_organization) => {}
                Stated::Unstated => continue,
            }
            match Standing::of(&facts)? {
                Standing::Active | Standing::Stopped => {}
                Standing::Closing | Standing::Closed => continue,
            }
            let Some(keeper) = self.keeper_of(product).await? else { continue };
            for wall in self.product_walls(product, &facts).await?.held {
                let opened = self.opened(wall).await?;
                let administrator = self.administrator_held(&keeper, &opened).await?;
                let _seat = self.administered(&opened, &keeper, &administrator).await?;
            }
        }
        Ok(())
    }
}
