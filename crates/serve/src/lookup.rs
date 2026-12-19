//! The open wall a request names.

use crate::front::Front;
use crate::opened::Opened;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    pub(crate) async fn opened(&self, wall: Uuid) -> Result<Opened, Refusal> {
        match self.opened.lock().await.get(&wall) {
            Some(Ok(opened)) => Ok(opened.clone()),
            Some(Err(closed)) => Err(Refusal::from(closed.clone())),
            None => Err(Refusal::WallUnknown),
        }
    }
}
