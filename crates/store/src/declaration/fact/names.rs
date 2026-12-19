//! The names the fact declarations table is written with.

use crate::stored::shared;
use sea_query::Iden;

impl FactDeclarationColumn {
    /// The columns of a row, in the order a row is written and read.
    pub fn row() -> impl Iterator<Item = Self> {
        [Self::Wall, Self::Tx, Self::Line, Self::Attribute, Self::FactType, Self::Low, Self::High, Self::Format, Self::Choices, Self::Required].into_iter()
    }
}

/// The names of the fact declarations table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactDeclarationColumn {
    /// The table.
    Table,
    /// The wall.
    Wall,
    /// The transaction that declared.
    Tx,
    /// The line within the transaction.
    Line,
    /// The attribute.
    Attribute,
    /// The fact type's number.
    FactType,
    /// The low limit.
    Low,
    /// The high limit.
    High,
    /// A text's format bits.
    Format,
    /// A text's allowed values, joined.
    Choices,
    /// Whether a start must state the fact: the number of its `Need`.
    Required,
    /// The table's key: a line once in its transaction.
    Key,
    /// The fact type is one of the six.
    TypeKnown,
    /// The need is one of `Need`'s.
    NeedKnown,
    /// A line number starts at 1.
    LineFromOne,
    /// The low limit is not above the high one.
    InOrder,
    /// A format is a text's or a decimal's only (a decimal's scale rides in it).
    FormatOfText,
    /// Allowed values in this column are a text's only.
    ChoicesOfText,
    /// A text has a format.
    TextFormatted,
    /// A decimal has a scale.
    DecimalScaled,
}

impl Iden for FactDeclarationColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::FactDeclarations.name(),
            Self::Wall => shared::WALL,
            Self::Tx => shared::TX,
            Self::Line => shared::LINE,
            Self::Attribute => "attribute_id",
            Self::FactType => "fact_type",
            Self::Low => "low",
            Self::High => "high",
            Self::Format => "format",
            Self::Choices => "choices",
            Self::Required => "required",
            Self::Key => "fact_declarations_key",
            Self::TypeKnown => "fact_declarations_type_known",
            Self::NeedKnown => "fact_declarations_need_known",
            Self::LineFromOne => "fact_declarations_line_from_one",
            Self::InOrder => "fact_declarations_in_order",
            Self::FormatOfText => "fact_declarations_format_of_text",
            Self::ChoicesOfText => "fact_declarations_choices_of_text",
            Self::TextFormatted => "fact_declarations_text_formatted",
            Self::DecimalScaled => "fact_declarations_decimal_scaled",
        }
    }
}
