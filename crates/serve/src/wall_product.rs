//! The product a wall is of, as the front's memory holds it.

use crate::front::Front;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The product the platform wall states `wall` of; `None` for a wall no product states (the platform wall, a wall founded alone).
    ///
    /// The platform wall's record is the one source (`products_of_wall`). The standings hold every wall a product states, so a wall not
    /// among them is of none and nothing is read; the product of one that is among them is read once and held, since no route gives a
    /// wall to a second product.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts.
    pub(crate) async fn product_of(&self, wall: Uuid) -> Result<Option<Uuid>, Refusal> {
        if !self.carried.read().await.contains_key(&wall) {
            return Ok(None);
        }
        if let Some(product) = self.wall_products.lock().await.get(&wall) {
            return Ok(Some(*product));
        }
        let mut stated = self.products_of_wall(wall).await?.into_keys();
        // Two products that state one wall are a record no route makes: the wall is taken for neither.
        let (Some(product), None) = (stated.next(), stated.next()) else { return Ok(None) };
        let _held = self.wall_products.lock().await.insert(wall, product);
        Ok(Some(product))
    }
}
