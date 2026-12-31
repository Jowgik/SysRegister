//! The route that reads a signed head.

use crate::{Front, Reply};
use base::id::Uuid;
use contract::anchored::HeadAnswer;
use contract::refusal::Refusal;
use contract::wire::NumberRead;
use seal::head::Anchored;
use serde_json::json;

impl Front {
    /// `GET /v1/walls/{wall}/heads/{number}`: the sealer's signed head of the wall at the number, from the head store through the
    /// engine's one reader of it (`Walls::signed_head`), which refuses a head that is not the wall's, not at the number or not signed
    /// by the sealer.
    pub(crate) async fn head(&self, wall: Uuid, asked: NumberRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, asked.read().received(), &action::operation::Operation::Read).await?.scope(Vec::new()).await?;
        match self.walls(&opened.environment).signed_head(&opened.writer, asked.number()).await? {
            Anchored::Latest(head) => Ok(Reply::ok(json!(HeadAnswer::of(&head)))),
            Anchored::Nothing => Err(Refusal::HeadUnknown),
        }
    }
}
