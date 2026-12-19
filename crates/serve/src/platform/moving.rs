//! The move of a product from one standing to another.

use super::product_walls::ProductWalls;
use super::standing::Standing;
use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::command::Changing;
use std::collections::BTreeMap;

impl Front {
    /// The product `product` moved to `standing` by the operator's act on the platform wall, for `reason`, and each of its walls `walls`
    /// standing so in `standings` once the act applied.
    ///
    /// # Errors
    /// The refusal of the act: the writer refuses a move the Product kind does not declare.
    pub(super) async fn product_moved(&self, standings: &mut BTreeMap<Uuid, Standing>, product: Uuid, walls: &ProductWalls, standing: Standing, reason: &str) -> Result<(), Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let change = Changing::new(product).stating(standing.state().stated()?);
        let _moved = Refusal::applied(&opened.writer.apply(self.platform.command(reason)?.changing(change)).await?)?;
        walls.stand(standings, &standing);
        Ok(())
    }
}
