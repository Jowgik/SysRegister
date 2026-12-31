//! The route that changes a token key's settings.

use crate::route::{Sent, body};
use crate::{Front, Reply, platform};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/token-keys/{publishable}/settings`: the token key `publishable` of the wall under the body's settings, which
    /// take the place of the ones it has whole. The settings before them stay in the record. The key the front holds for it is the same,
    /// so its agent stays the one that started its users, and a user who comes back signs in as the agent they have.
    ///
    /// # Errors
    /// The refusals of `proven_whole`; `TokenKeyUnknown` for a publishable id that is no token key of the wall; the refusals of the settings
    /// and of holding them to the wall; a closed or a stopped product's; the refusal of the platform's act.
    pub(crate) async fn token_key_settings(&self, wall: Uuid, publishable: Uuid, received: &Received, body: &Sent<body::TokenKeySettings>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _whole = self.proven_whole(&opened, received).await?;
        let usher = self.usher_named(wall, publishable).await?.resettled(body.read()?)?;
        self.held_to_wall(&opened, usher.terms()).await?;
        {
            let standings = self.carried.read().await;
            platform::admit(&standings, wall)?;
            self.usher_restated(&usher, received.claim().agent()).await?;
        }
        Ok(Reply::ok(json!(usher.shown(self.stands(&opened, &usher).await?)?)))
    }
}
