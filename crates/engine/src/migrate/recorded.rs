//! The names of the migrator's own table of the steps applied.

use sea_query::Iden;

/// The migrator's own table of the steps applied, and the two columns `Compat::admit` reads: the step's number and the
/// verdict the step's own field gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    /// The table.
    Table,
    /// The step's number.
    Version,
    /// The verdict the step was recorded with.
    Compat,
}

impl Iden for Recorded {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => "_sqlx_migrations",
            Self::Version => "version",
            Self::Compat => "compat",
        }
    }
}
