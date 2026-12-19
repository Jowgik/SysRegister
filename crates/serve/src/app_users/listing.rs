//! The route that reads a wall's token keys.

use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::token::TokenKeysAnswer;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/token-keys`: every token key of the wall, each with whether its usher's key stands there.
    ///
    /// # Errors
    /// The refusals of `proven_whole`; the refusals of the reads.
    pub(crate) async fn token_keys(&self, wall: Uuid, received: Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _whole = self.proven_whole(&opened, &received).await?;
        let mut keys = Vec::new();
        for usher in self.ushers_of(wall).await? {
            keys.push(usher.shown(self.stands(&opened, &usher).await?)?);
        }
        Ok(Reply::ok(json!(TokenKeysAnswer { wall: wall.to_string(), keys })))
    }
}
