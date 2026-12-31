//! A command written but not yet parsed.

use base::id::Uuid;
use trigger::claim::Received;

/// The ids a body's parse issued, in the order it asked for them, or none yet: a written command is parsed in the writer's turn
/// (`Command::parsed`), where the wall's kinds are in force, and its ids are recorded with it, so a replay hands the same ones back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issued {
    /// The body has not been parsed: the parse issues each id fresh.
    Never,
    /// The body was parsed and these ids were handed out, in order: a parse again hands them back in the same order.
    Recorded(Vec<Uuid>),
}

/// A command written and not yet parsed: the client's claim and proof, the body's exact bytes and the ids an earlier parse issued, when
/// a stored row held them. It holds no content, and its type has no way to ask for any: only the writer's parse
/// (`Unparsed::parsed`, in its turn, under the wall's kinds) makes the `Command` that does, so a command whose body is not read yet
/// cannot be mistaken for one that is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unparsed {
    pub(super) received: Received,
    pub(super) body: Vec<u8>,
    pub(super) issued: Issued,
    /// The stored envelope this written command was decoded from, none for a body that arrived fresh.
    pub(super) stored: Option<crate::command::Stored>,
}

impl Unparsed {
    /// A command carrying `body`, signed by `received` over `Written::hash_of(body)`, not yet parsed: the writer parses the body in its
    /// turn (`Unparsed::parsed`), under the kinds it holds then, issuing the ids the parse needs and recording them with the command.
    #[must_use]
    pub const fn new(received: Received, body: Vec<u8>) -> Self {
        Self { received, body, issued: Issued::Never, stored: None }
    }

    /// The claim and proof the client sent.
    pub(crate) const fn received(&self) -> &Received {
        &self.received
    }

    /// The body's exact bytes.
    pub(crate) fn body(&self) -> &[u8] {
        &self.body
    }

    /// What the first parse issued, when a row held it.
    pub(crate) const fn issued(&self) -> &Issued {
        &self.issued
    }
}
