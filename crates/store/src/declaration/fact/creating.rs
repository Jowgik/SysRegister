//! Creates the fact declarations table.


crate::schema!(FactDeclarations = 6 => "fact_declarations" => "The fact declarations table: the facts a transaction declared."; step FactDeclarations = 12, Record, Compatible, "fact declarations", || Statement::Create(Box::new(tagged(<FactDeclarationRow>::table()))));

use crate::declaration::fact::names::FactDeclarationColumn;
use crate::stored::{Kind, fact_type_known, from_first};
use base::fact::{FactType, Need};
use sea_query::{Expr, ExprTrait, Iden, Index, Table, TableCreateStatement};

impl FactDeclarationColumn {
    /// The table, created: its key and its checks.
    #[must_use]
    pub fn create() -> TableCreateStatement {
        use FactDeclarationColumn as C;
        let text = FactType::Text.number();
        let decimal = FactType::Decimal.number();
        // Each column check below holds unless its row breaks it: a format, or allowed values, on a row whose type is not
        // text; a text row with no format. The format column also holds a decimal's scale, so a format on a row that is neither
        // a text nor a decimal is refused, and a decimal row with no scale.
        let not_text_with = |column: C| Expr::col(C::FactType).ne(text).and(Expr::col(column).is_not_null()).not();
        let not_text_or_decimal_with = |column: C| Expr::col(C::FactType).ne(text).and(Expr::col(C::FactType).ne(decimal)).and(Expr::col(column).is_not_null()).not();
        Table::create()
            .table(C::Table)
            .col(Kind::Id.column(C::Wall))
            .col(Kind::Id.column(C::Tx))
            .col(Kind::Int.column(C::Line))
            .col(Kind::Id.column(C::Attribute))
            .col(Kind::Int.column(C::FactType))
            .col(Kind::Int.column(C::Low))
            .col(Kind::Int.column(C::High))
            .col(Kind::Int.absent_column(C::Format))
            .col(Kind::Bytes.absent_column(C::Choices))
            .col(Kind::Int.column(C::Required))
            .primary_key(Index::create().name(C::Key.unquoted()).col(C::Wall).col(C::Tx).col(C::Line))
            .check((C::TypeKnown, fact_type_known(C::FactType)))
            .check((C::NeedKnown, Expr::col(C::Required).is_in((1_i64..).take_while(|number| Need::from_number(*number).is_ok()))))
            .check((C::LineFromOne, from_first(C::Line, record::line::FIRST)))
            .check((C::InOrder, Expr::col(C::Low).lte(Expr::col(C::High))))
            .check((C::FormatOfText, not_text_or_decimal_with(C::Format)))
            .check((C::ChoicesOfText, not_text_with(C::Choices)))
            .check((C::TextFormatted, Expr::col(C::FactType).eq(text).and(Expr::col(C::Format).is_null()).not()))
            .check((C::DecimalScaled, Expr::col(C::FactType).eq(decimal).and(Expr::col(C::Format).is_null()).not()))
            .to_owned()
    }
}
