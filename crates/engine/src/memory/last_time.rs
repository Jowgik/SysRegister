//! The time of the wall's last transaction.

use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::mark::Read;
use base::time::Last as Since;
use sea_query::{Order, Query};
use store::stored::Stored;
use store::transaction::Column as TransactionColumn;
use store::wall;
use transaction::Header;

impl Work {
    /// The time of the wall's last transaction whose row holds its tag, or `Never` before its first: read once, when the wall's
    /// writer is started, in a transaction that reads around a failing row (`Work::begin_around`), so a header whose tag fails
    /// does not stop the wall from opening; its act is held out by the writer's audit.
    ///
    /// # Errors
    /// The database's refusal, or the transaction unit's refusal of a row it cannot read.
    pub(crate) async fn last_time(&mut self) -> Result<Since, Refusal> {
        let select = Prepared::select(
            &Query::select()
                .columns(Header::<crate::cause::Cause, Read>::columns())
                .from(TransactionColumn::Table)
                .and_where(wall::holds(self.wall(), TransactionColumn::Wall))
                .order_by(TransactionColumn::Time, Order::Desc)
                .to_owned(),
        )?;
        let rows: Vec<Header<crate::cause::Cause, Read>> = self.select(select).await?;
        Ok(match rows.first() {
            Some(header) => Since::was(header.time())?,
            None => Since::Never,
        })
    }
}
