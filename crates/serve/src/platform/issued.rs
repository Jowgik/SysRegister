//! The check that a wall to be founded was issued.

use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Environment;
use engine::refusal::Refusal as EngineRefusal;
use engine::writer::Clock;

impl Front {
    /// The wall was issued in `environment` and is not founded yet, as the platform wall records its issue (`issue_held`).
    ///
    /// A wall issued before an issue was an act has none there: the key service holds its key, which only an issue makes, and no wall of
    /// either database is it. No environment was kept of it, and it holds nothing, so its issue is recorded now, in the environment the
    /// portal's request names, by the same act as every other issue. Of two requests that record it at once the platform wall's writer
    /// applies the first and refuses the second, since the issue's unit is the wall's own id.
    ///
    /// # Errors
    /// `WallUnknown` for a wall never issued or founded already; `WallOfAnotherEnvironment`; the key service's refusal of the read; the
    /// refusals of `issue_held` and `issue_stated`.
    pub(crate) async fn issued_in(&self, wall: Uuid, environment: Environment) -> Result<(), Refusal> {
        match self.issue_held(wall).await? {
            Some(held) if held == environment => Ok(()),
            Some(_other) => Err(Refusal::WallOfAnotherEnvironment),
            None => match self.walls(&environment).issued(wall, Clock::System).await {
                Ok(_foundation) => self.issue_stated(wall, &environment).await,
                Err(EngineRefusal::WallKeyUnavailable) => Err(Refusal::WallUnknown),
                Err(other) => Err(other.into()),
            },
        }
    }
}
