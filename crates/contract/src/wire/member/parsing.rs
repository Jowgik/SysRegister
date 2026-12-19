//! Reads the request that joins a developer to a product.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::member::Member;
use crate::wire::member::body::MemberBody;
use crate::wire::wall_founding::WallFounding;
use base::id;

impl Member {
    /// The member of `POST /v1/platform/products/{product}/members`.
    ///
    /// # Errors
    /// As `product`.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: MemberBody = json(body)?;
        Ok(Self { developer: id::parse(&parsed.developer)?, sandbox: WallFounding::of(&parsed.sandbox)? })
    }
}
