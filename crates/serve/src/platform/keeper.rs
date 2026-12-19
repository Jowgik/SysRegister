//! The finding of a product's keeper on the platform wall.

use super::attributes::{KEEPER_SECRET, KEYHOLDER};
use super::stated::Stated;
use super::wall::Platform;
use crate::Front;
use crate::keeper::Keeper;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::attributes::{PRODUCT, PROJECT_WALL};
use contract::refusal::Refusal;
use engine::read::Read;
use record::fact::FactRow;
use std::collections::BTreeMap;
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Front {
    /// The keeper's unit of `product` and its current facts, the seed among them as the engine sealed it, when the product has one.
    pub(super) async fn keeper_unit(&self, product: Uuid) -> Result<Option<(Uuid, BTreeMap<Uuid, FactValue>)>, Refusal> {
        for unit in self.units_stating(PRODUCT, product).await? {
            let facts = self.platform_facts(unit).await?;
            match Stated::of(&facts, KEEPER_SECRET) {
                Stated::Value(_sealed) => return Ok(Some((unit, facts))),
                Stated::Unstated => {}
            }
        }
        Ok(None)
    }

    /// The keeper of `product`, its seed opened by the key service for the act it is to sign, when the product has one.
    ///
    /// # Errors
    /// The refusals of `Platform::opened_seed` and of reading the facts.
    pub(crate) async fn keeper_of(&self, product: Uuid) -> Result<Option<Keeper>, Refusal> {
        let Some((unit, facts)) = self.keeper_unit(product).await? else { return Ok(None) };
        let (Some(project), Some(holder)) = (Stated::of(&facts, PROJECT_WALL).id()?, Stated::of(&facts, KEYHOLDER).id()?) else {
            return Err(Refusal::PlatformSecretMalformed);
        };
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(unit)).equals(FactColumn::Attribute, Cell::Id(KEEPER_SECRET));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        let [sealed] = rows.as_slice() else { return Err(Refusal::PlatformSecretMalformed) };
        let seed = Platform::opened_seed(self.keys.as_ref(), self.platform.wall(), sealed).await?;
        Ok(Some(Keeper::of(product, project, holder, seed)))
    }
}
