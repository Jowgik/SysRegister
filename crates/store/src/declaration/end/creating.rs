//! Creates a table of ends.


crate::schema!(FactDeclarationEnds = 5 => "fact_declaration_ends" => "The fact declaration ends table: the declarations a transaction ended."; step FactDeclarationEnds = 13, Record, Compatible, "fact declaration ends", || Statement::Create(Box::new(tagged(<FactEndRow>::table()))));
crate::schema!(MeasureEnds = 8 => "measure_ends" => "The measure ends table: the measure declarations a transaction ended."; step MeasureEnds = 16, Record, Compatible, "measure ends", || Statement::Create(Box::new(tagged(<MeasureEndRow>::table()))));

use crate::declaration::end::end_column::EndColumn;
use crate::declaration::end::ends::Ends;
use crate::declaration::fact::FactDeclarationColumn;
use crate::declaration::measure::MeasureColumn;
use crate::stored::{Kind, from_first};
use sea_query::{ForeignKey, ForeignKeyCreateStatement, Index, Table, TableCreateStatement};

impl Ends {
    /// The table of ends, created: its key, the index that lets a declaration be ended once, the reference to the
    /// declaration it names and the check that a line starts at 1.
    #[must_use]
    pub fn create(&self) -> TableCreateStatement {
        Table::create()
            .table(self.clone())
            .col(Kind::Id.column(EndColumn::Wall))
            .col(Kind::Id.column(EndColumn::Tx))
            .col(Kind::Int.column(EndColumn::Line))
            .col(Kind::Id.column(EndColumn::EndsTx))
            .col(Kind::Int.column(EndColumn::EndsLine))
            .primary_key(Index::create().name(self.key()).col(EndColumn::Wall).col(EndColumn::Tx).col(EndColumn::Line))
            .index(Index::create().name(self.once()).col(EndColumn::Wall).col(EndColumn::EndsTx).col(EndColumn::EndsLine).unique())
            .foreign_key(self.reference().name(self.declaration()).from(self.clone(), (EndColumn::Wall, EndColumn::EndsTx, EndColumn::EndsLine)))
            .check((self.line_from_one(), from_first(EndColumn::Line, record::line::FIRST)))
            .to_owned()
    }

    /// The reference from the columns of an end that name a declaration to the declaration's own table.
    fn reference(&self) -> ForeignKeyCreateStatement {
        match self {
            Self::Fact => ForeignKey::create()
                .to(FactDeclarationColumn::Table, (FactDeclarationColumn::Wall, FactDeclarationColumn::Tx, FactDeclarationColumn::Line))
                .to_owned(),
            Self::Measure => {
                ForeignKey::create().to(MeasureColumn::Table, (MeasureColumn::Wall, MeasureColumn::Tx, MeasureColumn::Line)).to_owned()
            }
        }
    }
}
