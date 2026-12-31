//! The trigger of a command whose body was parsed.

use base::id::Uuid;
use trigger::claim::Received;

/// The trigger of a command whose body was parsed: the client's claim and proof as they arrived, the body's exact bytes and the ids the
/// parse issued, in order. Made only by the parse (`crate::body::parse`), so a command that holds one holds the content its body says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub(super) received: Received,
    pub(super) body: Vec<u8>,
    ids: Vec<Uuid>,
    /// The stored envelope this written command came from, none for a fresh body.
    pub(super) stored: Option<crate::command::Stored>,
}

impl Written {
    /// The claim and proof the client sent.
    pub(crate) const fn received(&self) -> &Received {
        &self.received
    }

    /// The body's exact bytes.
    pub(crate) fn body(&self) -> &[u8] {
        &self.body
    }

    /// The ids the parse issued, in order.
    pub(crate) fn ids(&self) -> &[Uuid] {
        &self.ids
    }

    /// This trigger as a parse that handed out `ids`, in order, makes it.
    pub(crate) const fn parsed(received: Received, body: Vec<u8>, ids: Vec<Uuid>) -> Self {
        Self { received, body, ids, stored: None }
    }
}
