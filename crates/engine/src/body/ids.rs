//! The ids a body's parse hands out.

use crate::command::unparsed::Issued;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal as EngineRefusal;
use base::id::{self, Uuid};
use std::collections::VecDeque;

/// Where the ids of a parse come from: issued fresh by the engine for a body not parsed before, or handed back in order from the ones
/// a parse of the same body issued then, so a replay makes the same transaction and the same units.
#[derive(Debug)]
pub enum Source {
    /// Each id is issued now.
    Fresh,
    /// Each id is the next of those stored.
    Replayed(VecDeque<Uuid>),
}

/// The ids a body's parse asks for, in the order it asks, each recorded as it is handed out.
#[derive(Debug)]
pub struct Ids {
    source: Source,
    issued: Vec<Uuid>,
}

impl Ids {
    /// The source for a written command: fresh when it was never parsed, the stored ids when it was.
    pub(super) fn of(issued: &Issued) -> Self {
        let source = match issued {
            Issued::Never => Source::Fresh,
            Issued::Recorded(ids) => Source::Replayed(ids.iter().copied().collect()),
        };
        Self { source, issued: Vec::new() }
    }

    /// The next id.
    ///
    /// # Errors
    /// `IdsExhausted` when a replay asks for more ids than its row stored.
    pub(super) fn next(&mut self) -> Result<Uuid, EngineRefusal> {
        let given = match &mut self.source {
            Source::Fresh => id::issue(),
            Source::Replayed(stored) => stored.pop_front().ok_or(Fault::IdsExhausted)?,
        };
        self.issued.push(given);
        Ok(given)
    }

    /// Every id handed out, in order, once the parse is over.
    ///
    /// # Errors
    /// `IdsLeft` when a replay leaves ids of its row unused.
    pub(super) fn finished(self) -> Result<Vec<Uuid>, EngineRefusal> {
        match self.source {
            Source::Fresh => Ok(self.issued),
            Source::Replayed(stored) if stored.is_empty() => Ok(self.issued),
            Source::Replayed(_left) => Err(Fault::IdsLeft.into()),
        }
    }
}
