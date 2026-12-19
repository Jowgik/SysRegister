//! Reads the request that founds a product's live wall.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::live::Live;
use crate::wire::live::body::LiveBody;
use crate::wire::wall_founding::WallFounding;
use base::id;

impl Live {
    /// The live wall of `POST /v1/platform/products/{product}/live`.
    ///
    /// # Errors
    /// As `Product::parse`.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: LiveBody = json(body)?;
        Ok(Self { developer: id::parse(&parsed.developer)?, live: WallFounding::of(&parsed.live)?, second_factor: parsed.second_factor })
    }
}
