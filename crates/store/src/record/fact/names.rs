//! The names the facts table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The names of the facts table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactColumn {
    /// The table.
    Table,
    /// The wall.
    Wall,
    /// The unit the fact is about.
    Unit,
    /// The attribute.
    Attribute,
    /// Which variant the value is.
    Tag,
    /// The value's bytes.
    Value,
    /// Whether the fact is asserted (true) or retracted (false).
    Stance,
    /// The transaction.
    Tx,
    /// The line within the transaction.
    Line,
    /// The table's key: a line once in its transaction.
    Key,
    /// A fact names a unit of its wall.
    UnitKey,
    /// The lookup of a unit's facts by attribute, which the read of the current fact of each unit and attribute walks.
    Current,
    /// A fact's tag is one of the tags a fact value has.
    TagKnown,
    /// A line number starts at 1.
    LineFromOne,
}

impl Iden for FactColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Facts.name(),
            Self::Wall => shared::WALL,
            Self::Unit => "unit_id",
            Self::Attribute => "attribute_id",
            Self::Tag => "value_tag",
            Self::Value => "value_bytes",
            Self::Stance => "stance",
            Self::Tx => shared::TX,
            Self::Line => shared::LINE,
            Self::Key => "facts_key",
            Self::UnitKey => "facts_unit",
            Self::Current => "facts_current",
            Self::TagKnown => "facts_tag_known",
            Self::LineFromOne => "facts_line_from_one",
        }
    }
}
