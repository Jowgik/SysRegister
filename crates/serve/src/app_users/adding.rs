//! The route that makes a token key.

use super::terms::Terms;
use super::usher::Usher;
use crate::route::{Sent, body};
use crate::{Front, Reply, platform};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/token-keys`: a token key of the wall with the body's settings, and the usher the front drew for it, kept on the
    /// platform wall. It signs nobody in until the wall's own acts let it (`crate::app_users`).
    ///
    /// # Errors
    /// The refusals of `proven_whole`; the node unit's `NotGranted` on the platform wall, which has no app users; the refusals of the settings
    /// and of holding them to the wall; a closed or a stopped product's; `TokenKeyHeld` for a wall that holds its token key; the refusal of the
    /// platform's act.
    pub(crate) async fn token_key_add(&self, wall: Uuid, received: &Received, body: &Sent<body::TokenKeyAdd>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _whole = self.proven_whole(&opened, received).await?;
        if wall == self.platform.wall() {
            return Err(Refusal::Node(node::refusal::Refusal::NotGranted));
        }
        let terms = Terms::of(body.read()?, id::issue())?;
        self.held_to_wall(&opened, &terms).await?;
        let usher = Usher::drawn(&opened,self.token_key_unit(wall).await?, terms)?;
        {
            let standings = self.carried.read().await;
            platform::admit(&standings, wall)?;
            self.usher_stated(&usher, received.claim().agent()).await?;
        }
        Ok(Reply::ok(json!(usher.shown(false)?)))
    }
}
