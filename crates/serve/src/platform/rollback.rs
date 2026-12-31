//! The administration's rollback of a product's environment walls to the prior kind versions.

use super::orderer::Orderer;
use super::standing::Standing;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::kind_rules::kinds::HeldKind;
use serde_json::json;

impl Front {
    /// Rolls both environment walls of `product` back to the prior version of every kind carried on them, on the administration's
    /// order. A wall never moves back (design.md 4.7): the project declares the earlier version's body as its next version, and the wall moves
    /// to it, each act tagged a rollback and naming the version it restores. Each act is signed by the product's keeper, whose seat is on every
    /// wall it founded, and its reason names who ordered it and why.
    ///
    /// Every version is declared before any wall moves, and no wall moves until the sealer has signed them all: until then the order is
    /// refused `HeadUnknown`, and the same order sent again finds what was declared and finishes.
    ///
    /// # Errors
    /// `ProductUnknown`; `ProductKeysUnheld`; `HeadUnknown`; the refusals of reading walls, declarations, declaring acts and applying acts.
    pub(crate) async fn rollback_definitions(&self, product: Uuid, orderer: &Orderer) -> Result<Reply, Refusal> {
        let _write = self.carried.write().await;
        let owned = self.ordered_product(product, orderer).await?;
        if !matches!(owned.standing, Standing::Active) {
            return Err(Refusal::ProductNotActive);
        }
        let keeper = self.keeper_of(product).await?.ok_or(Refusal::ProductKeysUnheld)?;
        let reason = format!("rolls the wall back to the last stable kind version, on the order of {}", orderer.words());
        let walls = self.product_walls(product, &owned.facts).await?;
        let project_opened = self.opened(keeper.project()).await?;
        let mut rolled = Vec::new();
        for wall in walls.held {
            if wall == keeper.project() {
                continue;
            }
            let opened = self.opened(wall).await?;
            let carriages = self.carriages(&opened).await?;
            let in_force = carriages.in_force(wall)?;
            for name in carriages.names() {
                let Some(current) = in_force.in_force(name) else {
                    continue;
                };
                rolled.extend(self.rolled_back(&project_opened, &keeper, &reason, (wall, name, current.version())).await?);
            }
        }
        let mut moves = Vec::with_capacity(rolled.len());
        for each in &rolled {
            moves.push((each.wall, self.moving_back(&project_opened, each).await?));
        }
        for (wall, carried) in &moves {
            let opened = self.opened(*wall).await?;
            let seat = self.seat(&opened, &keeper).await?.ok_or(Refusal::ProductKeysUnheld)?;
            let command = keeper.carries(&seat, &reason, carried)?;
            let outcome = opened.writer.apply(command).await?;
            let _applied = Refusal::applied(&outcome)?;
        }
        let count = i64::try_from(moves.len()).map_err(|_wide| Refusal::StepUnknown)?;
        Ok(Reply::ok(json!({"product": product.to_string(), "moved": count})))
    }
}
