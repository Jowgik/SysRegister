//! A table of a unit's lines.

use crate::record::fact::FactColumn;
use crate::record::value::HoldingColumn;
use sea_query::{DynIden, IntoIden};

/// A table of a unit's lines, its facts or its value, as the one select of a current line reads it (audit S10): which
/// line of a unit is the current one of an attribute or a measure is stated here once, for a unit's last fact, its last
/// holding row and a declaration in use alike. A line is later than another of the same unit and the same attribute or
/// measure when its unit's version is higher or, in one version (one transaction), its line is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lined {
    /// The facts: a line is of an attribute.
    Facts,
    /// The holding rows: a line is of a measure.
    Holdings,
}

impl Lined {
    /// The table, and its columns of the wall, the unit, the transaction, the line and what a line is of.
    pub(super) fn names(&self) -> [DynIden; 6] {
        match self {
            Self::Facts => [FactColumn::Table, FactColumn::Wall, FactColumn::Unit, FactColumn::Tx, FactColumn::Line, FactColumn::Attribute]
                .map(IntoIden::into_iden),
            Self::Holdings => {
                [HoldingColumn::Table, HoldingColumn::Wall, HoldingColumn::Unit, HoldingColumn::Tx, HoldingColumn::Line, HoldingColumn::Measure]
                    .map(IntoIden::into_iden)
            }
        }
    }
}
