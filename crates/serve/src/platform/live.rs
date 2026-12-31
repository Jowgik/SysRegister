//! The live wall added to a product made without one.

use super::standing::Standing;
use super::standings::stand;
use super::stated::Stated;
use crate::deploy::Target;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::attributes::{LIVE_WALL, PROJECT_WALL};
use contract::refusal::Refusal;
use contract::state;
use contract::wire::{self, Environment};
use engine::command::{Changing, FactAsk};
use record::fact::Stance;
use serde_json::json;

impl Front {
    /// `POST /v1/platform/products/{product}/live`: the live wall of a product made without one, founded under the product's project
    /// (its founding carries the project's sealed Agent act) and stated on the product, by a started developer's request. A product closing
    /// or closed is refused before anything (ADR 0011).
    pub(crate) async fn add_live(&self, product: Uuid, request: wire::Live) -> Result<Reply, Refusal> {
        let developer = request.developer();
        self.started_developer(developer).await?;
        let mut standings = self.carried.write().await;
        let facts = self.active_product(product).await?;
        match Stated::of(&facts, PROJECT_WALL) {
            Stated::Value(_wall) => {}
            Stated::Unstated => return Err(Refusal::ProductUnknown),
        }
        let (founding, second_factor) = request.into_live();
        let wall = founding.wall();
        // The product states its live wall once it is founded. The same wall asked for again is the same call sent again, whose answer its
        // sender may not have had: the front's own founding is answered again. Another wall is refused, and so is a founding the developer
        // signed, which is one act and is not applied twice.
        let held = Stated::of(&facts, LIVE_WALL).id()?;
        let repeated = match (held, founding.signing()) {
            (None, _) => false,
            (Some(stated), wire::Signing::Front) if stated == wall => true,
            (Some(_another), wire::Signing::Front) => return Err(Refusal::ProductLiveHeld),
            (Some(_stated), wire::Signing::Developer(_signed)) => return Err(Refusal::ProductLiveHeld),
        };
        // The live wall the developer signed is founded by their key; one that sent no key is founded by the front under the project
        // with the developer's Production keys begun on it (`keys`, `keeper`).
        let founded = match founding.into_signing() {
            wire::Signing::Developer(signed) => {
                self.issued_in(wall, Environment::Live).await?;
                Refusal::applied(&self.founded(wall, *signed).await?.outcome)?
            }
            wire::Signing::Front => self.found_environment(product, developer, wall, Target::Production, wire::Act::second(second_factor, wall, self.platform.wall())?).await?,
        };
        if !repeated {
            let platform = &self.platform;
            let opened = self.opened(platform.wall()).await?;
            let change = Changing::new(product).stating(FactAsk::new(LIVE_WALL, state::id(wall)?, Stance::Assert));
            let _stated = Refusal::applied(&opened.writer.apply(platform.command("states the product's live wall")?.changing(change)).await?)?;
            stand(&mut standings, &[wall], &Standing::Active);
        }
        Ok(Reply::ok(json!({"product": product.to_string(), "live_wall": wall.to_string(), "founding": founded.to_string()})))
    }
}
