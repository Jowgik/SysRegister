//! The route that takes a signed act.

use crate::front::Front;
use crate::reply::Reply;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;

impl Front {
    /// `POST /v1/walls/{wall}/acts`: the signed command applied by the wall's writer, which proves it against the wall's keys.
    pub(crate) async fn act(&self, wall: Uuid, act: wire::Act) -> Result<Reply, Refusal> {
        Ok(Reply::of_outcome(&self.apply(wall, act).await?))
    }
}
