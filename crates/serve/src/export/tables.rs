//! The tables an export answers.

use super::whole::Export;
use crate::ops::ExportKindAnswer;
use contract::refusal::Refusal;
use contract::wire::counted;

impl Export {
    /// The tables of the export's answer: each kind's two tables and its current rows.
    ///
    /// # Errors
    /// `CountBeyondRange` for a count past 63 bits.
    pub(super) fn tables(&self) -> Result<Vec<ExportKindAnswer>, Refusal> {
        let mut tables = Vec::with_capacity(self.kinds.len());
        for (place, kind) in self.kinds.iter().enumerate() {
            tables.push(ExportKindAnswer { kind: kind.kind.clone(), table: Self::table(place)?, history_table: Self::history(place)?, rows: counted(kind.chains.len())? });
        }
        Ok(tables)
    }
}
