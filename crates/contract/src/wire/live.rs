//! Is a product's live wall to be founded, read.

pub mod body;
mod parsing;

use crate::wire::factor::body::FactorBody;
use crate::wire::wall_founding::WallFounding;
use base::id::Uuid;

/// `POST /v1/platform/products/{product}/live`: the developer and the live wall's founding.
#[derive(Debug)]
pub struct Live {
    /// The developer who founds it.
    developer: Uuid,
    /// The live wall.
    live: WallFounding,
    /// The portal's word on a second factor, for the live wall.
    second_factor: Option<FactorBody>,
}

impl Live {
    /// The developer who founds it.
    #[must_use]
    pub const fn developer(&self) -> Uuid {
        self.developer
    }

    /// The live wall's founding, given up to be founded, and the portal's word on a second factor when it sent one.
    #[must_use]
    pub fn into_live(self) -> (WallFounding, Option<FactorBody>) {
        (self.live, self.second_factor)
    }
}
