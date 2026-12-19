//! Creates the measure declarations table.


crate::schema!(Measures = 9 => "measures" => "The measures table: the measures a transaction declared."; step Measures = 14, Record, Compatible, "measures", || Statement::Create(Box::new(tagged(<MeasureRow>::table()))));

use crate::declaration::measure::names::MeasureColumn;
use crate::stored::{Kind, from_first};
use sea_query::{Iden, Index, Table, TableCreateStatement};

impl MeasureColumn {
    /// The table, created: its key and the check that a line starts at 1.
    #[must_use]
    pub fn create() -> TableCreateStatement {
        Table::create()
            .table(Self::Table)
            .col(Kind::Id.column(Self::Wall))
            .col(Kind::Id.column(Self::Tx))
            .col(Kind::Int.column(Self::Line))
            .col(Kind::Id.column(Self::Measure))
            .primary_key(Index::create().name(Self::Key.unquoted()).col(Self::Wall).col(Self::Tx).col(Self::Line))
            .check((Self::LineFromOne, from_first(Self::Line, record::line::FIRST)))
            .to_owned()
    }
}
