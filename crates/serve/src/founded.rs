//! A pending wall founded in its engine.

use crate::admission::admitted;
use crate::front::Front;
use crate::opened::Opened;
use crate::pending::Pending;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use engine::outcome::Outcome;

impl Front {
    /// The wall founded with its first key and its founding act, its writer held open: the founding act's outcome and the wall's
    /// environment.
    pub(crate) async fn founded(&self, wall: Uuid, founding: wire::Founding) -> Result<(Outcome, Environment), Refusal> {
        admitted(founding.command().signed()?.claim(), wall)?;
        let Pending { environment, foundation } = self.pending.lock().await.remove(&wall).ok_or(Refusal::WallUnknown)?;
        let (key, command) = founding.into_parts();
        let (writer, outcome) = self.walls(&environment).found(foundation, key, command).await?;
        let _none = self.opened.lock().await.insert(wall, Ok(Opened { environment: environment.clone(), writer }));
        Ok((outcome, environment))
    }
}
