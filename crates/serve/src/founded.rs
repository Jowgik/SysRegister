//! An issued wall founded in its engine.

use crate::admission::admitted;
use crate::front::Front;
use crate::opened::Opened;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use engine::outcome::Outcome;
use engine::writer::Clock;

impl Front {
    /// The wall founded with its first key and its founding act, its writer held open: the founding act's outcome and the wall's
    /// environment, the one its issue on the platform wall states (`issue_held`). Of two foundings of one wall at once the engine starts
    /// one writer and refuses the other.
    ///
    /// # Errors
    /// `WallUnknown` for a wall the platform wall holds no issue of, or founded already; the refusals of `issue_held`, of the key service
    /// and of the founding.
    pub(crate) async fn founded(&self, wall: Uuid, founding: wire::Founding) -> Result<Founded, Refusal> {
        admitted(founding.command().signed()?.claim(), wall)?;
        let environment = self.issue_held(wall).await?.ok_or(Refusal::WallUnknown)?;
        let foundation = self.walls(&environment).issued(wall, Clock::System).await?;
        let (key, command) = founding.into_parts();
        let (writer, outcome) = self.walls(&environment).found(foundation, key, command).await?;
        let _none = self.opened.lock().await.insert(wall, Ok(Opened { environment: environment.clone(), writer }));
        Ok(Founded { outcome, environment })
    }
}

/// A wall founded in its engine (`Front::founded`).
#[derive(Debug)]
pub struct Founded {
    /// The founding act's outcome.
    pub(crate) outcome: Outcome,
    /// The wall's environment.
    pub(crate) environment: Environment,
}
