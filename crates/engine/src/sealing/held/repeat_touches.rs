//! What a repeat bears on.

use super::found::{HeldBy, Touched};
use super::why::Why;
use crate::repeat::RepeatRow;
use base::mark::Read;
use std::collections::BTreeSet;

impl RepeatRow<Read> {
    /// What the repeat bears on: the units, nodes and keys its command touches (`Command::touched`); for a command whose bytes do not
    /// read, the repeat itself, by its trigger, named with that refusal (`Why::CommandUnreadable`), never a hold of nothing.
    pub(super) fn touches(&self) -> Touched {
        match self.command() {
            Ok(command) => Touched::untagged(self.trigger(), command.touched()),
            Err(refused) => Touched { ids: BTreeSet::from([self.trigger()]), by: HeldBy { act: self.trigger(), why: Why::CommandUnreadable(refused) } },
        }
    }
}
