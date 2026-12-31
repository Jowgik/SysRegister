//! A command as it is sent to the writer.

use crate::command::unparsed::{Issued, Unparsed};
use crate::command::whole::Command;
use base::id::Uuid;

/// A command as it is sent to the writer or read from its row: whole, or written and not yet parsed.
#[derive(Debug, Clone)]
pub enum Sent {
    /// A command that holds its content.
    Made(Box<Command>),
    /// A command signed over a body, whose content only the writer's parse makes.
    Written(Box<Unparsed>),
}

/// Every command that is made whole (a command, a declaring command, a founding one) is sent as one that holds its content.
impl<Made: Into<Command>> From<Made> for Sent {
    fn from(made: Made) -> Self {
        Self::Made(Box::new(made.into()))
    }
}

impl From<Unparsed> for Sent {
    fn from(unparsed: Unparsed) -> Self {
        Self::Written(Box::new(unparsed))
    }
}

impl Sent {
    /// The ids a written command's first parse issued, in order, or none for any command not written or a body not yet parsed.
    #[must_use]
    pub fn issued(&self) -> &[Uuid] {
        match self {
            Self::Made(command) => command.issued(),
            Self::Written(unparsed) => match unparsed.issued() {
                Issued::Recorded(ids) => ids,
                Issued::Never => &[],
            },
        }
    }

    /// The transaction this stored command names, when its bytes hold one: a command made whole names its content's, and a
    /// written body's first issued id is its transaction. Used to place a repeat row's sealed values in the wall's sequence by its
    /// block, since a repeat has no transaction row of its own.
    pub(crate) fn transaction(&self) -> Option<Uuid> {
        match self {
            Self::Made(command) => Some(command.transaction()),
            Self::Written(unparsed) => match unparsed.issued() {
                Issued::Recorded(ids) => ids.first().copied(),
                Issued::Never => None,
            },
        }
    }
}
