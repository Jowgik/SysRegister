//! The name of the table of a unit's row.

use super::prepared::Prepared;
use crate::refusal::Refusal;
use sea_query::DynIden;
use store::stored::Stored;

impl Prepared {
    /// The name of the table of `S`.
    ///
    /// # Errors
    /// As `table_named`.
    pub(crate) fn table_of<S: Stored>() -> Result<DynIden, Refusal> {
        Self::table_named(S::table().get_table_name())
    }
}
