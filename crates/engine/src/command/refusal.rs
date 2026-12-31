//! What a command is refused with for what it read: the code and its words alone, so the cause that carries it names no command.

use crate::words::{Said, Words};

/// Why a command is refused for what it read (docs/design.md section 2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReadRefusal {
    /// A unit the command read is not at the version it read: another act changed it since, or it is no unit of the wall. The command
    /// writes nothing; the caller reads again and asks again.
    Moved,
}

base::coded! {
    ReadRefusal passes []
    Moved = base::Code::Moved,
}

impl ReadRefusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Moved => Said::Own(Words::new("A unit the command read is no longer at the version it read.", "Read the unit again and ask again with the new version.")),
        }
    }
}
