//! The proving of a presented proof, the one door to a caller.

use super::presented::Presented;
use super::proven::Caller;
use super::unproved::Unproved;
use crate::{Front, admitted, now_micros};
use base::fact::Facts;
use trigger::claim::Received;

impl Front {
    /// The proof proven, the one door to a `Caller`: the claim names the wall within its window and a current key of the wall proves it,
    /// checked against the keys the wall's rows hold (the same current keys the writer checks a command's signature against). The
    /// portal's key on a product's wall is proven as `proven` proves a portal's read. A key's place read is proven under the key's own
    /// wall.
    ///
    /// # Errors
    /// `Unproved::Refused` for an unknown wall, a claim of another wall or outside its window, a proof that cannot be read, and the
    /// refusals of the place read; `Unproved::Unproven` when no current key proves the claim.
    pub(crate) async fn proved(&self, presented: Presented<'_>) -> Result<Caller, Unproved> {
        match presented {
            Presented::On { wall, received } => {
                let opened = self.opened(wall).await.map_err(Unproved::Refused)?;
                admitted(received.claim(), wall).map_err(Unproved::Refused)?;
                let at = now_micros().map_err(Unproved::Refused)?;
                if received.proof().key() == self.portal.id() && wall != self.platform.wall() {
                    let _reader = self.proven(&opened, &received).await.map_err(Unproved::Refused)?;
                } else {
                    let keys = self.wall_keys(&opened).await.map_err(Unproved::Refused)?;
                    let _proven = Received::clone(&received).verify(&keys, at, Facts::None).map_err(Unproved::Unproven)?;
                }
                Ok(Caller { key: received.proof().key(), agent: received.claim().agent(), wall, environment: opened.environment })
            }
            Presented::Placed { ask } => {
                let (wall, agent) = self.place_proved(ask).await.map_err(Unproved::Refused)?;
                let opened = self.opened(wall).await.map_err(Unproved::Refused)?;
                Ok(Caller { key: ask.key(), agent, wall, environment: opened.environment })
            }
            // The sign-in is counted for its token key, under the limit of the wall's environment, once its ID token has held: so a page
            // that holds none uses up nothing of the token key it names.
            Presented::SigningIn { wall, ask } => {
                let opened = self.opened(wall).await.map_err(Unproved::Refused)?;
                let (_usher, signed) = self.signed_in(wall, ask).await.map_err(Unproved::Refused)?;
                let agent = self.user_id(wall, &signed).await.map_err(Unproved::Refused)?;
                Ok(Caller { key: ask.sign_in().publishable(), agent, wall, environment: opened.environment })
            }
        }
    }
}
