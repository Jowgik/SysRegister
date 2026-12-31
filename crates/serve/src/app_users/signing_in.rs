//! The route that signs an app user in.

use super::proving::SignInProved;
use super::sign_in_ask::SignInAsk;
use crate::{Front, Reply, limit, platform};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::token::SignedInAnswer;
use serde_json::json;
use trigger::key::KeyNamed;

impl Front {
    /// `POST /v1/walls/{wall}/sign-in`: the user the ID token names, signed in on the device whose key the body holds: their agent started,
    /// joined to the token key's roles and given the device's key, each step only when the wall does not hold it. The issuer's key the
    /// token held under is kept on the platform wall before the first of these acts, which name it (`issuer_key_kept`). The whole is held to
    /// what every write is (`Front::apply`): the product's cap, and its standing under the read side of `carried`.
    ///
    /// # Errors
    /// The refusals of `signed_in`; `TokenKeyNotStanding` while the usher's key is not begun on the wall; the cap's and the standing's; the
    /// refusals of `issuer_key_kept` and of each act.
    pub(crate) async fn sign_in(&self, wall: Uuid, ask: &SignInAsk) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let SignInProved { usher, signed } = self.signed_in(wall, ask).await?;
        if !self.stands(&opened, &usher).await? {
            return Err(Refusal::TokenKeyNotStanding);
        }
        if self.limit.is_some() {
            limit::admit(self.limit, self.walls(&opened.environment).measure().await?)?;
        }
        let agent = self.user_id(wall, &signed).await?;
        let standings = self.carried.read().await;
        platform::admit(&standings, wall)?;
        self.issuer_key_kept(&usher, &signed).await?;
        self.user_started(&opened, &usher, agent, &signed).await?;
        self.user_joined(&opened, &usher, agent, &signed).await?;
        let key = self.device_begun(&opened, &usher, agent, &signed).await?;
        drop(standings);
        Ok(Reply::ok(json!(SignedInAnswer {
            wall: wall.to_string(),
            agent: agent.to_string(),
            origin: key.named(&KeyNamed::Origin).to_string(),
            key: key.named(&KeyNamed::Id).to_string(),
        })))
    }
}
