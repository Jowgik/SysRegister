//! The names a table of ends is written with.

use sea_query::Iden;

/// The table of ends a kind of declaration has, and the names of its constraints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ends {
    /// The ends of fact declarations.
    Fact,
    /// The ends of measure declarations.
    Measure,
}

impl Ends {
    /// The name of the table.
    #[must_use]
    pub const fn table(&self) -> &'static str {
        match self {
            Self::Fact => crate::table::Table::FactDeclarationEnds.name(),
            Self::Measure => crate::table::Table::MeasureEnds.name(),
        }
    }

    /// The name of the table's key: a line once in its transaction.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Fact => "fact_declaration_ends_key",
            Self::Measure => "measure_ends_key",
        }
    }

    /// The name of the reference to the declaration an end names.
    #[must_use]
    pub const fn declaration(&self) -> &'static str {
        match self {
            Self::Fact => "fact_declaration_ends_declaration",
            Self::Measure => "measure_ends_declaration",
        }
    }

    /// The name of the unique index that lets a declaration be ended once.
    #[must_use]
    pub const fn once(&self) -> &'static str {
        match self {
            Self::Fact => "fact_declaration_ends_once",
            Self::Measure => "measure_ends_once",
        }
    }

    /// The name of the check that a line number starts at 1.
    #[must_use]
    pub const fn line_from_one(&self) -> &'static str {
        match self {
            Self::Fact => "fact_declaration_ends_line_from_one",
            Self::Measure => "measure_ends_line_from_one",
        }
    }
}

impl Iden for Ends {
    fn unquoted(&self) -> &str {
        self.table()
    }
}
