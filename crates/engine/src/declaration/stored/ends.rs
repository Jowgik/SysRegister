//! How an end row is written and read back, for every kind of declaration.

use crate::declaration::fact::FactEndRow;
use crate::declaration::measure::MeasureEndRow;
use store::declaration::end::Ends;

/// How an end row is stored, written once for every kind of declaration: `$row` is the end row, stored in the table of ends
/// `$ends`.
macro_rules! stored {
    ($row:ident, $ends:expr, $table:ident) => {
        impl<M> ::store::stored::Reaches for $row<M> {
            const REACH: ::store::stored::Reach<Self::Column> = ::store::stored::Reach::of(
                ::store::table::Table::$table,
                ::store::declaration::end::EndColumn::Wall,
                ::store::declaration::end::EndColumn::Tx,
                ::store::stored::Cover::Leaf,
                ::store::stored::Keep::Nothing,
            );
        }

        impl<M> ::store::stored::Stored for $row<M> {
            type Mark = M;
            type Column = ::store::declaration::end::EndColumn;
            const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Reached(<Self as ::store::stored::Reaches>::REACH);
            type Refusal = $crate::declaration::refusal::Refusal;

            fn table() -> ::sea_query::TableCreateStatement {
                let ends: ::store::declaration::end::Ends = $ends;
                ends.create()
            }

            fn columns() -> Vec<::store::declaration::end::EndColumn> {
                {
                use ::store::declaration::end::EndColumn;
                vec![EndColumn::Wall, EndColumn::Tx, EndColumn::Line, EndColumn::EndsTx, EndColumn::EndsLine]
            }
            }

            fn cells(&self) -> Result<Vec<::store::stored::Cell>, base::refusal::Refusal> {
                use ::store::stored::Cell;
                use $crate::declaration::end::Ended;
                let ending = self.ends();
                Ok(vec![
                    Cell::Id(Ended::wall(self)),
                    Cell::Id(self.tx()),
                    Cell::Int(self.line()),
                    Cell::Id(ending.tx()),
                    Cell::Int(ending.line()),
                ])
            }
        }

        impl ::store::stored::Lends for $row {}

        impl ::store::stored::Reads for $row<::base::mark::Read> {
            fn read(cells: &dyn ::store::stored::Cells<::store::declaration::end::EndColumn>) -> Result<Self, $crate::declaration::refusal::Refusal> {
                use ::store::declaration::end::EndColumn;
                let (wall, tx, line) = (cells.id(&EndColumn::Wall)?, cells.id(&EndColumn::Tx)?, cells.int(&EndColumn::Line)?);
                let ending = $crate::declaration::end::Ending::stored(cells.id(&EndColumn::EndsTx)?, cells.int(&EndColumn::EndsLine)?)?;
                Self::stored(wall, tx, line, ending)
            }
        }
    };
}


stored!(FactEndRow, Ends::Fact, FactDeclarationEnds);


stored!(MeasureEndRow, Ends::Measure, MeasureEnds);
