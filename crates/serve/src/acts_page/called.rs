//! What each act of a page called.

use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::whole::operation_word;
use engine::cause::Cause;
use engine::read::{Call, Read};
use std::collections::BTreeMap;
use store::stored::Cell;

/// What one act called: the operations its act node records, the one operation when its content was one, and the operation kind
/// its stored command names.
#[derive(Debug)]
pub struct ActCalled {
    /// The operation, when the act's content was one.
    pub(super) operation: Option<String>,
    /// Every operation the act called, in ascending order.
    pub(super) operations: Vec<String>,
    /// The operation kind, when the act called one and its stored command reads back.
    pub(super) kind: Option<String>,
}

impl Front {
    /// What each act of `transactions` called, by its transaction: two statements, the acts' nodes and their stored commands, each naming
    /// the transactions asked.
    ///
    /// # Errors
    /// The refusals of the reads.
    pub(super) async fn called(&self, opened: &Opened, transactions: &[Uuid]) -> Result<BTreeMap<Uuid, ActCalled>, Refusal> {
        if transactions.is_empty() {
            return Ok(BTreeMap::new());
        }
        let walls = self.walls(&opened.environment);
        let named = Read::<action::node::Row<Cause, Marked>>::of()?.among(store::action::node::Column::Transaction, transactions.iter().map(|transaction| Cell::Id(*transaction)).collect());
        let nodes: Vec<action::node::Row<Cause, Marked>> = walls.select(&opened.writer, &named).await?;
        let mut operations: BTreeMap<Uuid, Vec<String>> = BTreeMap::new();
        for node in &nodes {
            let called: Vec<String> = node.called().operations().iter().map(|operation| String::from(operation_word(operation))).collect();
            if !called.is_empty() {
                let _one_an_act = operations.insert(node.transaction(), called);
            }
        }
        let calls = walls.calls_of(&opened.writer, transactions, &opened.writer.kinds().await?).await?;
        let mut called = BTreeMap::new();
        for transaction in transactions {
            let kind = match calls.get(transaction) {
                Some(Call::Kind(made)) => Some(String::from(made.name())),
                Some(Call::Generic | Call::Unread(_)) | None => None,
            };
            let mut held = Vec::new();
            if let Some(found) = operations.remove(transaction) {
                held = found;
            }
            let operation = if held.len() == 1 { held.first().cloned() } else { None };
            let _one_an_act = called.insert(*transaction, ActCalled { operation, operations: held, kind });
        }
        Ok(called)
    }
}
