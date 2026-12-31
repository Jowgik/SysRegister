//! The proving of a presented proof, the one door to a caller.

use super::presented::Presented;
use super::proven::Caller;
use super::unproved::Unproved;
use crate::{Front, Opened, admitted, now_micros};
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
            Presented::On { wall, received, calls } => {
                let opened = self.opened(wall).await.map_err(Unproved::Refused)?;
                if received.proof().key() == self.portal.id() && wall != self.platform.wall() {
                    admitted(received.claim(), wall).map_err(Unproved::Refused)?;
                    let _reader = self.proven(&opened, &received, &calls).await.map_err(Unproved::Refused)?;
                    Ok(Caller { key: received.proof().key(), agent: received.claim().agent(), wall, environment: opened.environment })
                } else {
                    self.keyed(opened, &received).await
                }
            }
            Presented::Act { wall, received } => {
                let opened = self.opened(wall).await.map_err(Unproved::Refused)?;
                self.keyed(opened, &received).await
            }
            Presented::Placed { ask } => {
                let proved = self.place_proved(ask).await.map_err(Unproved::Refused)?;
                let opened = self.opened(proved.wall).await.map_err(Unproved::Refused)?;
                Ok(Caller { key: ask.key(), agent: proved.agent, wall: proved.wall, environment: opened.environment })
            }
            // The sign-in is counted for its token key, under the limit of the wall's environment, once its ID token has held: so a page
            // that holds none uses up nothing of the token key it names.
            Presented::SigningIn { wall, ask } => {
                let opened = self.opened(wall).await.map_err(Unproved::Refused)?;
                let proved = self.signed_in(wall, ask).await.map_err(Unproved::Refused)?;
                let agent = self.user_id(wall, &proved.signed).await.map_err(Unproved::Refused)?;
                Ok(Caller { key: ask.sign_in().publishable(), agent, wall, environment: opened.environment })
            }
        }
    }

    /// The caller a current key of the wall `opened` proves, by the wall's own key rows. The key's role is judged where the request is
    /// served: by `Front::proven` for a route, by the writer for an act.
    ///
    /// # Errors
    /// As `proved`.
    async fn keyed(&self, opened: Opened, received: &Received) -> Result<Caller, Unproved> {
        let wall = opened.writer.wall();
        admitted(received.claim(), wall).map_err(Unproved::Refused)?;
        let at = now_micros().map_err(Unproved::Refused)?;
        let keys = self.wall_keys(&opened).await.map_err(Unproved::Refused)?;
        let _proven = received.clone().verify(&keys, at, Facts::None).map_err(Unproved::Unproven)?;
        Ok(Caller { key: received.proof().key(), agent: received.claim().agent(), wall, environment: opened.environment })
    }
}
