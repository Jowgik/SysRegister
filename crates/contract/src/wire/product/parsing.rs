//! Reads the request that makes a product.

use crate::refusal::Refusal;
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
    /// `NotBase64`; the abstract unit's refusal of an id; a founding's refusals; `ProductCarriedWithoutProject` for a
    /// `product` id with no `project`; `WallsWithoutProject` for a live wall, a sandbox wall or a second factor with no `project`.
    pub fn of(body: ProductBody) -> Result<Self, Refusal> {
        let walls = match (&body.project, &body.product) {
            (None, Some(_carried)) => return Err(Refusal::ProductCarriedWithoutProject),
            (None, None) => {
                if body.live.is_some() || body.sandbox.is_some() || body.second_factor.is_some() {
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
                live: body.live.as_ref().map(WallFounding::of).transpose()?,
                sandbox: body.sandbox.as_ref().map(WallFounding::of).transpose()?,
                second_factor: body.second_factor,
            })),
        };
        Ok(Self { developer: id::parse(&body.developer)?, organization: id::parse(&body.organization)?, name: body.name, walls })
    }
}
