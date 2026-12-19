//! Reads the attempts table of a wall for the audit.

use crate::attempts::audited::Audited;
use crate::attempts::names::AttemptColumn;
use crate::attempts::row::AttemptRow;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::mark::Read;
use sea_query::Query;
use store::stored::Stored;

impl Audited {
    /// The attempts table of the wall `work` serves, read by the audit inside `work`, a transaction that reads around a failing row.
    ///
    /// # Errors
    /// The database's refusal, or the refusal of a row that cannot be read.
    pub(crate) async fn read(work: &mut Work) -> Result<Self, Refusal> {
        let select = Prepared::select(
            &Query::select().columns(AttemptRow::<Read>::columns()).from(AttemptColumn::Table).and_where(store::wall::holds(work.wall(), AttemptColumn::Wall)).to_owned(),
        )?;
        let held = work.select::<AttemptRow<Read>>(select.clone()).await?;
        let failing = work.failing_tags::<AttemptRow<Read>>(select).await?;
        Ok(Self { held, failing })
    }
}
