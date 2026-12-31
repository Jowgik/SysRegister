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
use record::fact::{FactRow, Stance};
use std::collections::BTreeMap;

/// A product's Keeper unit on the platform wall (`Front::keeper_unit`).
#[derive(Debug)]
pub struct KeeperUnit {
    /// The unit.
    pub(super) unit: Uuid,
    /// Its current facts, the seed among them as the engine sealed it.
    pub(super) facts: BTreeMap<Uuid, FactValue>,
}

impl Front {
    /// The keeper's unit of `product` and its current facts, the seed among them as the engine sealed it, when the product has one.
    pub(super) async fn keeper_unit(&self, product: Uuid) -> Result<Option<KeeperUnit>, Refusal> {
        for unit in self.units_stating(PRODUCT, product).await? {
            let facts = self.platform_facts(unit).await?;
            match Stated::of(&facts, KEEPER_SECRET) {
                Stated::Value(_sealed) => return Ok(Some(KeeperUnit { unit, facts })),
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
        let Some(KeeperUnit { unit, facts }) = self.keeper_unit(product).await? else { return Ok(None) };
        let (Some(project), Some(holder)) = (Stated::of(&facts, PROJECT_WALL).id()?, Stated::of(&facts, KEYHOLDER).id()?) else {
            return Err(Refusal::PlatformSecretMalformed);
        };
        // The seed is the unit's current KEEPER_SECRET row: a restore after a delete states a new seed (`Front::restored_after_delete`),
        // and the row before it stays in the record.
        let opened = self.opened(self.platform.wall()).await?;
        let rows: Vec<FactRow<Marked>> = self.live.current_facts(&opened.writer, unit).await?;
        let sealed: Vec<&FactRow<Marked>> = rows.iter().filter(|row| row.attribute() == KEEPER_SECRET && matches!(row.stance(), Stance::Assert)).collect();
        let [sealed] = sealed.as_slice() else { return Err(Refusal::PlatformSecretMalformed) };
        let seed = Platform::opened_seed(self.keys.as_ref(), self.platform.wall(), sealed).await?;
        Ok(Some(Keeper::of(product, project, holder, seed)))
    }
}
