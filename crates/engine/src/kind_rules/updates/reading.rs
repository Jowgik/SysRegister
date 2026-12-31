//! Reads the updates of a wall's kinds back from the stored commands of its acts.

use crate::command::Sent;
use crate::kind_rules::updates::tag::Stepped;
use crate::kind_rules::updates::update::{Update, Updated};
use crate::read::Read;
use crate::recorded::row::{CommandColumn, CommandRow};
use crate::recorded::{Act, Unkept};
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use std::collections::BTreeMap;
use store::stored::Cell;

impl Stepped {
    /// Whether an act that makes `changes` changes of units carries a data step.
    const fn by(changes: usize) -> Self {
        if changes == 0 { Self::Nothing } else { Self::Units }
    }
}

impl Updated {
    /// The updates the command `sent`, stored with the act `act` of `wall`, states: a command made whole by its content, a written one by its
    /// body, read by the body's one translation of its action's facts.
    fn of(wall: Uuid, act: Uuid, sent: &Sent) -> Self {
        let read = match sent {
            Sent::Made(command) => {
                let content = command.content();
                Update::each(wall, act, content.action_facts(), &Stepped::by(content.changes().len()), content.reason()).map_err(Refusal::from)
            }
            Sent::Written(unparsed) => crate::body::updating(unparsed).and_then(|body| Ok(Update::each(wall, act, &body.facts, &Stepped::by(body.changes), &body.reason)?)),
        };
        match read {
            Ok(updates) => Self::Read(updates),
            Err(refusal) => Self::Unread(refusal),
        }
    }
}

impl Act {
    /// The updates of the wall's kinds the act makes, read from its stored command, a refused act's too: what it asked.
    ///
    /// # Errors
    /// `Unkept` when no command is stored with the act or its bytes are no command.
    pub fn updates(&self, wall: Uuid) -> Result<Updated, Unkept> {
        Ok(Updated::of(wall, self.id(), &self.sent()?))
    }
}

impl Walls {
    /// The updates of the wall's kinds each act of `transactions` makes, by its transaction, in the wall `by` serves, read from the stored
    /// commands by one read. An act whose command is not stored is not in the map.
    ///
    /// # Errors
    /// The database's refusal, the refusal of a row whose tag fails and of bytes that are no command.
    pub async fn updates_of(&self, by: &Writer, transactions: &[Uuid]) -> Result<BTreeMap<Uuid, Updated>, Refusal> {
        if transactions.is_empty() {
            return Ok(BTreeMap::new());
        }
        let asked = Read::<CommandRow<base::mark::Read>>::of()?.among(CommandColumn::Tx, transactions.iter().map(|transaction| Cell::Id(*transaction)).collect());
        let rows: Vec<CommandRow<base::mark::Read>> = self.select(by, &asked).await?;
        rows.iter().map(|row| Ok((row.tx(), Updated::of(by.wall(), row.tx(), &row.sent()?)))).collect()
    }
}
