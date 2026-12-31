//! The stored form of a trigger the writer started for a kind.

use crate::command::initiated::Initiated;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use trigger::source::Caused;

/// A trigger the writer started for a kind: the wall, the trigger's id, the agent, then its cause (`Caused`).
impl Part for Initiated {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.wall());
        put.id(self.id());
        put.id(self.agent());
        self.caused().put(put);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (wall, id, agent) = (take.id()?, take.id()?, take.id()?);
        Ok(Self::restored(wall, id, agent, Caused::take(take)?))
    }
}
