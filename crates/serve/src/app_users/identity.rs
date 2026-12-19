//! The one agent id a user has on a wall.

use crate::Front;
use crate::token::SignedIn;
use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use contract::refusal::Refusal;
use engine::refusal::Refusal as EngineRefusal;

/// Names the identity the tag is made over, so it is no row's and no other use's.
const USER_TAG: &str = "app_users.user";

impl Front {
    /// The id of the agent the user of `signed` is on `wall`: made from the wall, the issuer and the subject under the wall's key, which the
    /// key service holds. The same user has the same id at every sign-in, so no list of users is searched; and since it is keyed, no one
    /// who knows a subject can tell its agent, nor the agent's id its subject (design.md section 10). Its time is the wall's own.
    ///
    /// # Errors
    /// `WallKeyUnavailable`; the abstract unit's refusals of the leaf and the id.
    pub(crate) async fn user_id(&self, wall: Uuid, signed: &SignedIn) -> Result<Uuid, Refusal> {
        let leaf = Domain::Action.leaf(&[Field::Text(USER_TAG.into()), Field::Text(signed.issuer().into()), Field::Text(signed.subject().into())])?;
        let tag = self.keys.wall_key(wall).await?.tag(&leaf).map_err(EngineRefusal::from)?;
        Ok(id::derive(tag, id::micros(wall)?)?)
    }
}
