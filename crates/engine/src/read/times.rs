//! Reads the time of each transaction asked.

use super::table::Read;
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cell;
use store::transaction::Column as TransactionColumn;

/// The transactions one statement names: Postgres binds at most 65,535 values in a statement.
const AT_ONCE: usize = 1_000;

impl Walls {
    /// The time of each of `transactions` in the wall `by` serves, by its transaction: what a unit's start time is read from (its
    /// starting act's time). A transaction the wall does not hold is not in the map.
    ///
    /// # Errors
    /// The database's refusal and the refusal of a row whose tag fails.
    pub async fn transaction_times(&self, by: &Writer, transactions: &[Uuid]) -> Result<BTreeMap<Uuid, i64>, Refusal> {
        // Units started by one act name one transaction, and a statement binds a bounded number of values.
        let asked: Vec<Uuid> = transactions.iter().copied().collect::<BTreeSet<Uuid>>().into_iter().collect();
        let mut times = BTreeMap::new();
        for some in asked.chunks(AT_ONCE) {
            let named = Read::<transaction::Header<Cause, base::mark::Read>>::of()?.among(TransactionColumn::Id, some.iter().map(|transaction| Cell::Id(*transaction)).collect());
            let headers: Vec<transaction::Header<Cause, base::mark::Read>> = self.select(by, &named).await?;
            times.extend(headers.iter().map(|header| (header.id(), header.time())));
        }
        Ok(times)
    }
}
