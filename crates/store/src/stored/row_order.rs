//! The order a row's columns are written in.

/// A row's columns, in the order a row is written and read: the one home, so every declaration reads its order here and the
/// caller supplies the columns its own column type gives (`row()`).
///
/// One case, as base::mark's marks: the compile proof refuses an empty enum and a struct with no field, and ban 17 refuses a
/// struct of one private field, and the case carries nothing, so anyone may make it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowOrder {
    /// The row's columns, in the order a row is written and read, as the caller's column type gives them.
    ByItsColumns,
}

impl RowOrder {
    /// The columns, in the order a row is written and read.
    #[must_use]
    pub fn to_vec<C>(self, columns: impl IntoIterator<Item = C>) -> Vec<C> {
        match self {
            Self::ByItsColumns => columns.into_iter().collect(),
        }
    }
}
