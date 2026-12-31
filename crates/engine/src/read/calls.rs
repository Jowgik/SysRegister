//! Reads what each act asked called, from its stored command.

use super::table::Read;
use crate::command::{CallShown, Realized};
use crate::kind_rules::kinds::WallKinds;
use crate::recorded::row::{CommandColumn, CommandRow};
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use std::collections::BTreeMap;
use store::stored::Cell;

/// What an act called, as its stored command says it (design.md section 9: "Every command is stored whole with the act it made").
#[derive(Debug, Clone)]
pub enum Call {
    /// The act called this operation kind.
    Kind(CallShown),
    /// The act called no operation kind: its content is the unit primitives it names.
    Generic,
    /// The stored command does not read back under the kinds the wall holds in force: the refusal of its bytes or of its body.
    Unread(Refusal),
}

impl Walls {
    /// What each act of `transactions` called, by its transaction, in the wall `by` serves: its stored command read back under `kinds`, the
    /// kinds the wall holds in force (`Writer::kinds`), each personal argument withheld (`Command::call_shown`). An act whose command is
    /// not stored is not in the map.
    ///
    /// # Errors
    /// The database's refusal and the refusal of a row whose tag fails.
    pub async fn calls_of(&self, by: &Writer, transactions: &[Uuid], kinds: &WallKinds) -> Result<BTreeMap<Uuid, Call>, Refusal> {
        if transactions.is_empty() {
            return Ok(BTreeMap::new());
        }
        let asked = Read::<CommandRow<base::mark::Read>>::of()?.among(CommandColumn::Tx, transactions.iter().map(|transaction| Cell::Id(*transaction)).collect());
        let rows: Vec<CommandRow<base::mark::Read>> = self.select(by, &asked).await?;
        let mut calls = BTreeMap::new();
        for row in &rows {
            let call = match row.sent().and_then(|sent| sent.replayed(kinds)) {
                Ok(command) => match command.call_shown(kinds) {
                    Realized::Kind(shown) => Call::Kind(shown),
                    Realized::Generic => Call::Generic,
                },
                Err(refusal) => Call::Unread(refusal),
            };
            let _one_a_transaction = calls.insert(row.tx(), call);
        }
        Ok(calls)
    }
}
