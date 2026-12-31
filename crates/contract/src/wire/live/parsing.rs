//! Reads the request that founds a product's live wall.

use crate::refusal::Refusal;
use crate::wire::live::Live;
use crate::wire::live::body::LiveBody;
use crate::wire::wall_founding::WallFounding;
use base::id;

impl Live {
    /// The live wall of `POST /v1/platform/products/{product}/live`.
    ///
    /// # Errors
    /// As `Product::of`.
    pub fn of(body: LiveBody) -> Result<Self, Refusal> {
        Ok(Self { developer: id::parse(&body.developer)?, wall: WallFounding::of(&body.live)?, second_factor: body.second_factor })
    }
}
