//! The rename of a product.

use super::order_bodies::RenameAnswer;
use super::standing::Standing;
use super::text::text;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::attributes::NAME;
use contract::refusal::Refusal;
use engine::command::{Changing, FactAsk};
use record::fact::Stance;
use serde_json::json;

impl Front {
    /// `POST /v1/platform/products/{product}/rename`: the product's name stated anew by the operator's act, on the order of its
    /// organization's owner, who is named in the act. The names before it stay in the record. A product in use or stopped is renamed; one
    /// closing or closed is not. The name the product holds already is answered the same and stated by no second act, so an order sent
    /// again is answered as the first.
    pub(crate) async fn rename_product(&self, product: Uuid, developer: Uuid, name: String) -> Result<Reply, Refusal> {
        self.started_developer(developer).await?;
        let _alone = self.carried.write().await;
        let owned = self.owned_product(product, developer).await?;
        match owned.standing {
            Standing::Active | Standing::Stopped => {}
            Standing::Closing | Standing::Closed => return Err(Refusal::ProductNotActive),
        }
        let named = text(&name)?;
        if owned.facts.get(&NAME) != Some(&named) {
            let opened = self.opened(self.platform.wall()).await?;
            let change = Changing::new(product).stating(FactAsk::new(NAME, named, Stance::Assert));
            let reason = format!("renames the product on the order of its organization's owner, the developer {developer}");
            let _renamed = Refusal::applied(&opened.writer.apply(self.platform.command(&reason)?.changing(change)).await?)?;
        }
        Ok(Reply::ok(json!(RenameAnswer { product: product.to_string(), name })))
    }
}
