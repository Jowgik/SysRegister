//! Reads the request that joins a developer to a product.

use crate::refusal::Refusal;
use crate::wire::member::Member;
use crate::wire::member::body::MemberBody;
use crate::wire::wall_founding::WallFounding;
use base::id;

impl Member {
    /// The member of `POST /v1/platform/products/{product}/members`.
    ///
    /// # Errors
    /// As `Product::of`.
    pub fn of(body: &MemberBody) -> Result<Self, Refusal> {
        Ok(Self { developer: id::parse(&body.developer)?, sandbox: WallFounding::of(&body.sandbox)? })
    }
}
