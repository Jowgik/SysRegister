//! A command sent, made ready for the writer's turn.

use crate::body::erasure::ErasureBody;
use crate::body::parse::{parse, parse_replayed};
use crate::body::refusal::Refusal;
use crate::body::whole::Body;
use crate::command::erasing::Erasing;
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

    /// The erasures the stored body lists, read alone and as written, without today's confirmations: an erasure names a unit and
    /// facts by their ids, so no kind is needed to read it.
    ///
    /// # Errors
    /// `NotJson` or `ShapeWrong` for a body that is no body; the refusal of an erasure it lists (`ErasureBody::listed`).
    fn erasing(&self) -> Result<Erasing, EngineRefusal> {
        let body: Body = serde_json::from_slice(self.body()).map_err(|error| Refusal::of(&error))?;
        ErasureBody::listed(body.erasures.as_deref(), true)
    }

    /// This historical command made ready for replay or history read: a body stored before today's required fields is read as it was.
    ///
    /// # Errors
    /// The body parse's refusal (`parse_replayed`).
    pub(crate) fn replayed(&self, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
        parse_replayed(self, kinds)
    }
}

impl Sent {
    /// This command made ready for the writer's turn: a written command parsed from its body under `kinds`, every other command as it is.
    ///
    /// # Errors
    /// The body parse's refusal (`parse`).
    pub fn parsed(&self, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
        match self {
            Self::Made(command) => Ok(Command::clone(command)),
            Self::Written(unparsed) => unparsed.parsed(kinds),
        }
    }

    /// The erasures this command makes, as its content lists them, with no kind asked.
    ///
    /// # Errors
    /// As `Unparsed::erasing`, for a written command.
    pub(crate) fn erasing(&self) -> Result<Erasing, EngineRefusal> {
        match self {
            Self::Made(command) => Ok(Erasing::Listed(command.erasures().to_vec())),
            Self::Written(unparsed) => unparsed.erasing(),
        }
    }

    /// This historical command made ready for replay or history read: a written body stored before today's required fields is read as
    /// it was, while a live command is parsed by `parsed`.
    ///
    /// # Errors
    /// The body parse's refusal (`parse_replayed`).
    pub(crate) fn replayed(&self, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
        match self {
            Self::Made(command) => Ok(Command::clone(command)),
            Self::Written(unparsed) => unparsed.replayed(kinds),
        }
    }
}
