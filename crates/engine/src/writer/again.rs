//! Repeats a recorded erasure.

use super::applying::Applying;
use crate::cause::Cause;
use crate::recorded::row::CommandRow;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use sea_query::{Expr, ExprTrait, Query};
use store::stored::{Cell, Stored};
use store::wall;

impl Applying {
    /// The keys of the erasure act `transaction` destroyed again from the record (ADR 0012, Atomicity): its stored command is read
    /// back, its erasures taken as a start takes them (`ErasureAct::recorded`), and the keys `destroyed` reads are destroyed. An act the
    /// record holds as refused erased nothing, and destroys nothing.
    ///
    /// # Errors
    /// `RowNotFound` when the wall holds no transaction or no command of that id; the refusals of reading the command and its
    /// erasures back; the refusals of `destroyed`.
    pub(super) async fn again(&self, transaction: Uuid) -> Result<u64, Refusal> {
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let headers = Query::select()
            .columns(transaction::Header::<Cause, Read>::columns())
            .from(store::transaction::Column::Table)
            .and_where(wall::holds(self.wall, store::transaction::Column::Wall))
            .and_where(Expr::col(store::transaction::Column::Id).eq(Expr::val(Cell::Id(transaction).value())))
            .to_owned();
        let headers: Vec<transaction::Header<Cause, Read>> = work.select(Prepared::select(&headers)?).await?;
        let header = headers.first().ok_or(Refusal::RowNotFound)?;
        let commands = Query::select()
            .columns(CommandRow::<Read>::columns())
            .from(crate::recorded::row::CommandColumn::Table)
            .and_where(wall::holds(self.wall, crate::recorded::row::CommandColumn::Wall))
            .and_where(Expr::col(crate::recorded::row::CommandColumn::Tx).eq(Expr::val(Cell::Id(transaction).value())))
            .to_owned();
        let commands: Vec<CommandRow<Read>> = work.select(Prepared::select(&commands)?).await?;
        let sent = commands.first().ok_or(Refusal::RowNotFound)?.sent()?;
        match crate::keys::ErasureAct::recorded(header, &sent)? {
            Some(act) => self.destroyed(&act).await,
            None => Ok(0),
        }
    }
}
