//! Whether what a content read still stands.

use crate::command::content::Content;
use base::id::Uuid;

impl Content {
    /// Whether what the content read still stands: `Stands::Moved` with the first unit it read that is no longer as read, a reading of
    /// another wall than `wall` among them, and so is a reading whose unit `now` gives no version or another version than the one read.
    /// `now` is the unit's last version in the writer's memory, in the writer's turn, so the answer is the act's own turn's and no other
    /// act can come between it and the write.
    ///
    /// # Errors
    /// The refusal `now` gave for a unit, whole: a unit whose stored versions break its chain has no last version to compare.
    pub(crate) fn moved_since_read(&self, wall: Uuid, now: impl Fn(Uuid) -> Result<record::state::Last, record::refusal::Refusal>) -> Result<Stands, record::refusal::Refusal> {
        for read in &self.reads {
            if read.wall != wall {
                return Ok(Stands::Moved(read.unit()));
            }
            match now(read.unit)? {
                record::state::Last::Was(was) if was.version() == read.version => {}
                record::state::Last::Was(_) | record::state::Last::Never => return Ok(Stands::Moved(read.unit())),
            }
        }
        Ok(Stands::AsRead)
    }
}

/// Whether the units a content read still stand as read (`Content::moved_since_read`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stands {
    /// Every unit read is at the version read.
    AsRead,
    /// This unit, the first one read that is not.
    Moved(Uuid),
}
