//! A command presented for its trigger to be taken.

use crate::command::origination::Origination;
use crate::command::presented::Presented;
use crate::command::sent::Sent;
use crate::command::whole::Command;
use crate::kind_rules::kinds::WallKinds;
use base::refusal::Refusal as UnitRefusal;

impl Sent {
    /// The hash the command's trigger signs: the command's own for one that signs the command, the body's for a written one.
    ///
    /// # Errors
    /// `FieldTooLong` when a part is longer than a leaf holds.
    pub fn presented_hash(&self) -> Result<[u8; 32], UnitRefusal> {
        match self {
            Self::Made(command) => command.presented_hash(),
            Self::Written(unparsed) => unparsed.hash(),
        }
    }
}

impl Command {
    /// The command as the writer takes its trigger from it, with its hash rebuilt from what the command holds now.
    #[must_use]
    pub fn received(&self) -> Presented {
        Presented { origination: self.origination.clone(), hash: self.presented_hash(), claimed: self.content.called(), called: self.content.called() }
    }

    /// The command as the wall writer takes its trigger from it: what it calls is decided from the kinds the wall holds, so a trigger
    /// signed under another grant than the held kind's is refused with `ActionNotOperation`.
    #[must_use]
    pub(crate) fn received_under(&self, kinds: &WallKinds) -> Presented {
        Presented { origination: self.origination.clone(), hash: self.presented_hash(), claimed: self.content.called(), called: self.content.called_under(kinds) }
    }

    /// The hash the command's trigger signs: the command's own for a trigger that signs the command (`Signs`, `Delivered`) and for one
    /// the writer starts, the body's for a written one (`Written::hash`), whose command is made from the body and so is what the body
    /// says.
    ///
    /// # Errors
    /// `FieldTooLong` when a part is longer than a leaf holds.
    pub fn presented_hash(&self) -> Result<[u8; 32], UnitRefusal> {
        if let Some(stored) = self.stored() {
            return Ok(stored.hash());
        }
        match &self.origination {
            Origination::Written(written) => written.hash(),
            Origination::Signs(_) | Origination::Delivered(_) | Origination::Initiated(_) => self.hash(),
        }
    }
}
