//! What a repeat bears on.

use super::why::Why;
use crate::repeat::RepeatRow;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeSet;

impl RepeatRow<Read> {
    /// What the repeat bears on: the units, nodes and keys its command touches (`Command::touched`); for a command whose bytes do not
    /// read, the repeat itself, by its trigger, named with that refusal (`Why::CommandUnreadable`), never a hold of nothing.
    pub(super) fn touches(&self) -> (Uuid, BTreeSet<Uuid>, Why) {
        match self.command() {
            Ok(command) => (self.trigger(), command.touched(), Why::TagFailed),
            Err(refused) => (self.trigger(), BTreeSet::from([self.trigger()]), Why::CommandUnreadable(refused)),
        }
    }
}
