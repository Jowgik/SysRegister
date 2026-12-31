//! Reads what the writer derives from the acts the wall's record holds.

use super::applying::Applying;
use crate::recorded::Record;
use crate::refusal::Refusal;
use crate::sealing::held;
use crate::store::Work;
use crate::timed::Timed;

impl Applying {
    /// What the writer keeps of the wall's acts, taken again from the record in one read of it, in a database transaction of its own
    /// that writes nothing: the kinds of trigger the record holds, and the erasures whose keys are to be destroyed (`undestroyed`).
    /// It is read at the writer's start, when the audit's hold changes and after a batch that failed, so neither is a list of its own.
    pub(super) async fn read_acts(&mut self) -> Result<(), Refusal> {
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let record = Record::sealed_in(&mut work, self.wall).await;
        let record = work.ended(record).await?;
        self.timed = Timed::replayed(self.wall, record.acts(), &held::Hold::of(&self.held, &self.failing), self.memory.kinds())?;
        self.unerased = self.undestroyed(&record)?;
        Ok(())
    }
}
