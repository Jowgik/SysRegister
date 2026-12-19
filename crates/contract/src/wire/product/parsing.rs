//! Reads the request that makes a product.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::product::Product;
use crate::wire::product::body::ProductBody;
use crate::wire::product::founded::Founded;
use crate::wire::product::issue::Issue;
use crate::wire::product::walls::Walls;
use crate::wire::wall_founding::WallFounding;
use base::id;

impl Product {
    /// The product of `POST /v1/platform/products`.
    ///
    /// # Errors
    /// `BodyNotJson`, `NotBase64`; the abstract unit's refusal of an id; a founding's refusals; `ProductCarriedWithoutProject` for a
    /// `product` id with no `project`; `WallsWithoutProject` for a live wall, a sandbox wall or a second factor with no `project`.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: ProductBody = json(body)?;
        let walls = match (&parsed.project, &parsed.product) {
            (None, Some(_carried)) => return Err(Refusal::ProductCarriedWithoutProject),
            (None, None) => {
                if parsed.live.is_some() || parsed.sandbox.is_some() || parsed.second_factor.is_some() {
                    return Err(Refusal::WallsWithoutProject);
                }
                Walls::Recorded
            }
            (Some(project), carried) => Walls::Founded(Box::new(Founded {
                id: match carried {
                    Some(carried) => Issue::Carried(id::parse(carried)?),
                    None => Issue::Here,
                },
                project: WallFounding::of(project)?,
                live: parsed.live.as_ref().map(WallFounding::of).transpose()?,
                sandbox: parsed.sandbox.as_ref().map(WallFounding::of).transpose()?,
                second_factor: parsed.second_factor,
            })),
        };
        Ok(Self { developer: id::parse(&parsed.developer)?, organization: id::parse(&parsed.organization)?, name: parsed.name, walls })
    }
}
