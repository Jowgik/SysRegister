//! Reads the kinds of trigger the wall's record holds.

use super::applying::Applying;
use crate::refusal::Refusal;
use crate::sealing::held;
use crate::store::Work;
use crate::timed::Timed;

impl Applying {
    /// The kinds of trigger the wall's record holds, read in a database transaction of its own that writes nothing.
    pub(super) async fn recorded_kinds(&self) -> Result<Timed, Refusal> {
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let record = crate::recorded::Record::sealed_in(&mut work, self.wall).await;
        Timed::replayed(self.wall, work.ended(record).await?.acts(), held::Hold::of(&self.held, &self.failing), self.memory.kinds())
    }
}
