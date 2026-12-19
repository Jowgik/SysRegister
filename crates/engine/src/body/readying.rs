//! A command sent, made ready for the writer's turn.

use crate::body::parse::parse;
use crate::command::sent::Sent;
use crate::command::unparsed::Unparsed;
use crate::command::whole::Command;
use crate::kind_rules::kinds::WallKinds;
use crate::refusal::Refusal as EngineRefusal;

impl Unparsed {
    /// This command made ready for the writer's turn: parsed from its body under `kinds`, which gives the command that holds its content.
    ///
    /// # Errors
    /// The body parse's refusal (`parse`).
    pub(crate) fn parsed(&self, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
        parse(self, kinds)
    }
}

impl Sent {
    /// This command made ready for the writer's turn: a written command parsed from its body under `kinds`, every other command as it is.
    ///
    /// # Errors
    /// The body parse's refusal (`parse`).
    pub(crate) fn parsed(&self, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
        match self {
            Self::Made(command) => Ok(Command::clone(command)),
            Self::Written(unparsed) => unparsed.parsed(kinds),
        }
    }
}
