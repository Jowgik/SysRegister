//! The check that a wall to be founded was issued.

use crate::{Front, Pending};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Environment;
use engine::refusal::Refusal as EngineRefusal;
use engine::writer::Clock;

impl Front {
    /// The wall was issued in `environment` and is not founded yet. A wall issued before this front started is taken up again here: the key
    /// service holds its key, which only an issue makes, and no wall of either database is it. No environment was kept of it, and it
    /// holds nothing, so it is of the one the portal's request names.
    ///
    /// # Errors
    /// `WallUnknown` for a wall never issued or founded already; `WallOfAnotherEnvironment`; the key service's refusal of the read.
    pub(crate) async fn issued_in(&self, wall: Uuid, environment: Environment) -> Result<(), Refusal> {
        let mut pending = self.pending.lock().await;
        match pending.get(&wall) {
            Some(pending) if pending.environment == environment => Ok(()),
            Some(_other) => Err(Refusal::WallOfAnotherEnvironment),
            None if self.opened.lock().await.contains_key(&wall) => Err(Refusal::WallUnknown),
            None => match self.walls(&environment).issued(wall, Clock::System).await {
                Ok(foundation) => {
                    let _none = pending.insert(wall, Pending { environment, foundation });
                    Ok(())
                }
                Err(EngineRefusal::WallKeyUnavailable) => Err(Refusal::WallUnknown),
                Err(other) => Err(other.into()),
            },
        }
    }
}
