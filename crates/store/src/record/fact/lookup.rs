//! Builds the lookup of a unit's facts.

use crate::record::fact::names::FactColumn;
use sea_query::{Iden, Index, IndexCreateStatement};

/// The table's own statements, each a step of the schema.
impl FactColumn {
    /// The step that makes the facts of one unit and attribute found by a key: the current fact of a unit and attribute is the
    /// row no later line of the same unit and attribute follows (`Lined::current`), and without this index each row of a wall
    /// meets every other row of its table, so a command of N units costs N times N.
    #[must_use]
    pub fn current_lookup() -> IndexCreateStatement {
        Index::create().name(Iden::to_string(&FactColumn::Current)).table(FactColumn::Table).col(FactColumn::Wall).col(FactColumn::Unit).col(FactColumn::Attribute).to_owned()
    }
}
