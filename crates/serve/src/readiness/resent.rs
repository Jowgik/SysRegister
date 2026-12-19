//! The command check 4 sends twice.

use base::id::Uuid;
use contract::refusal::Refusal;
use engine::command::{Sent, Started};
use engine::recorded::{Entry, Kept, Record};

/// The command check 4 sends twice: the latest act of the record whose trigger an origin signed, by its transaction and its trigger,
/// with its command as the record stores it.
#[derive(Debug)]
pub struct Resent {
    pub(super) transaction: Uuid,
    pub(super) trigger: Uuid,
    pub(super) command: Sent,
}

impl Resent {
    /// The latest act of `record`, in sealed order, whose command is stored and whose trigger an origin signed; none when the record
    /// holds no such act. A trigger the writer started for a kind is the writer's own, which no caller retries, so it is passed over.
    ///
    /// # Errors
    /// The engine's refusal of stored bytes that are no command.
    pub(super) fn latest(record: &Record) -> Result<Option<Self>, Refusal> {
        for act in record.acts().iter().rev() {
            if let Entry::Act(header, Kept::Row(row)) = act.entry() {
                let command = row.sent()?;
                if Self::signed(&command) {
                    return Ok(Some(Self { transaction: header.id(), trigger: header.trigger(), command }));
                }
            }
        }
        Ok(None)
    }

    /// Whether an origin signed the command's trigger: every written command, and a whole command its origin started.
    fn signed(command: &Sent) -> bool {
        match command {
            Sent::Written(_unparsed) => true,
            Sent::Made(made) => match made.started() {
                Started::ByOrigin => true,
                Started::ByKind(_initiated) => false,
            },
        }
    }
}
