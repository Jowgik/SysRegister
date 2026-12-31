//! The restore of a product after its delete (ADR 0017, points 1 and 3; ADR 0011:12; founder, 2026-12-21: "then C").

use super::attributes::KEEPER_SECRET;
use super::orderer::Orderer;
use super::product_walls::ProductWalls;
use super::standing::Standing;
use super::stated::Stated;
use crate::Front;
use crate::keeper::restoring::Kept;
use crate::keeper::Keeper;
use base::fact::FactValue;
use base::id::Uuid;
use contract::attributes::{NAME, ORGANIZATION};
use contract::refusal::Refusal;
use contract::secret;
use engine::command::{Changing, FactAsk};
use record::fact::Stance;
use serde_json::Value;
use std::collections::BTreeMap;

impl Front {
    /// The keys of a product closing or closed, made again on the order of `orderer`, before the act that moves it to active: refused
    /// `ProductNameHeld` before any act when another product of its organization holds its name, in use or stopped. Each wall the
    /// product holds (a removed member's sandbox wall stays closed) takes a new key of the product's keeper, begun by the wall's
    /// platform administration agent, whose key the delete did not end; then the keeper ends nothing that is ended and makes the
    /// developer's new keys as a restore of a stopped product does (`keys_renewed`). Every key the delete ended stays ended (ADR
    /// 0011:12). The keeper's new key is of a new seed, stated on the platform wall first; a restore that stopped after it is finished by
    /// the same order, nothing done twice.
    ///
    /// # Errors
    /// `ProductNameHeld`; `AdministrationMissing` for a wall with no administration agent's key, a product deleted before it was started;
    /// `ProductWallOwnKeyed` for a product with no keeper; the refusals of the reads and of each act.
    pub(super) async fn renewed_after_delete(&self, product: Uuid, facts: &BTreeMap<Uuid, FactValue>, walls: &ProductWalls, orderer: &Orderer) -> Result<Vec<Value>, Refusal> {
        self.name_free(product, facts).await?;
        if walls.held.is_empty() {
            return Ok(Vec::new());
        }
        let mut keeper = self.keeper_of(product).await?.ok_or(Refusal::ProductWallOwnKeyed)?;
        let mut ended = false;
        for wall in &walls.held {
            match self.kept(&self.opened(*wall).await?, &keeper).await? {
                Kept::Ended => ended = true,
                Kept::Standing | Kept::Unbegun => {}
            }
        }
        if ended {
            keeper = self.keeper_renewed(product, &keeper).await?;
        }
        let words = orderer.words();
        for wall in &walls.held {
            let administrator = self.administrator_of(*wall).await?.ok_or(Refusal::AdministrationMissing)?;
            self.keeper_begun(&self.opened(*wall).await?, &keeper, &administrator, &words).await?;
        }
        let seated = self.closing(Some(keeper), &walls.held).await?;
        self.keys_renewed(product, &seated).await
    }

    /// The keeper of `product` with a new seed, drawn now and stated on its Keeper unit by the operator's act, sealed by the engine: the
    /// old seed's key stays ended on every wall.
    ///
    /// # Errors
    /// `ProductWallOwnKeyed` for a product with no Keeper unit; the refusal of the act; `RandomUnread`.
    async fn keeper_renewed(&self, product: Uuid, keeper: &Keeper) -> Result<Keeper, Refusal> {
        let unit = self.keeper_unit(product).await?.ok_or(Refusal::ProductWallOwnKeyed)?.unit;
        let renewed = Keeper::of(product, keeper.project(), keeper.holder(), secret::drawn()?);
        let change = Changing::new(unit).stating(FactAsk::new(KEEPER_SECRET, FactValue::bytes(renewed.sealed().as_slice())?, Stance::Assert));
        let opened = self.opened(self.platform.wall()).await?;
        let _kept = Refusal::applied(&opened.writer.apply(self.platform.command("keeps the keeper's new seed of a product restored after its delete, sealed by the key service")?.changing(change)).await?)?;
        Ok(renewed)
    }

    /// `product`'s name, as `facts` state it, held by no other product of its organization that is in use or stopped.
    ///
    /// # Errors
    /// `ProductNameHeld`; the refusals of the reads.
    async fn name_free(&self, product: Uuid, facts: &BTreeMap<Uuid, FactValue>) -> Result<(), Refusal> {
        let organization = Stated::of(facts, ORGANIZATION).id()?.ok_or(Refusal::ProductUnknown)?;
        let name = match Stated::of(facts, NAME) {
            Stated::Value(name) => name,
            Stated::Unstated => return Err(Refusal::ProductUnknown),
        };
        for other in self.units_stating(ORGANIZATION, organization).await? {
            if other == product {
                continue;
            }
            let theirs = self.platform_facts(other).await?;
            let held = match Standing::of(&theirs)? {
                Standing::Active | Standing::Stopped => true,
                Standing::Closing | Standing::Closed => false,
            };
            if held && theirs.get(&NAME) == Some(name) {
                return Err(Refusal::ProductNameHeld);
            }
        }
        Ok(())
    }
}
