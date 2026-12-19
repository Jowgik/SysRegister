//! Reads the rows a unit's versions wrote.

use super::table::Read;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use store::record::fact::FactColumn;
use store::record::value::HoldingColumn;
use store::stored::Cell;

/// The rows a unit's versions' transactions wrote of it, as the dated read takes them.
#[derive(Debug)]
pub struct Written {
    pub(super) facts: Vec<record::fact::FactRow<base::mark::Read>>,
    pub(super) holdings: Vec<record::value::HoldingRow<base::mark::Read>>,
}

impl Walls {
    /// The facts and the holdings of `unit` that the transactions of `versions` wrote, each read through the wall's predicate. None
    /// when there is no version.
    ///
    /// # Errors
    /// The database's refusal and the refusal of a row whose tag fails.
    pub(super) async fn rows_of(&self, by: &Writer, unit: Uuid, versions: &[record::state::VersionRow<base::mark::Read>]) -> Result<Written, Refusal> {
        let carried: Vec<Cell> = versions.iter().map(|row| Cell::Id(row.tx())).collect();
        if carried.is_empty() {
            return Ok(Written { facts: Vec::new(), holdings: Vec::new() });
        }
        let facts = self.select(by, &Read::<record::fact::FactRow<base::mark::Read>>::of()?.equals(FactColumn::Unit, Cell::Id(unit)).among(FactColumn::Tx, carried.clone())).await?;
        let holdings = self.select(by, &Read::<record::value::HoldingRow<base::mark::Read>>::of()?.equals(HoldingColumn::Unit, Cell::Id(unit)).among(HoldingColumn::Tx, carried)).await?;
        Ok(Written { facts, holdings })
    }
}
