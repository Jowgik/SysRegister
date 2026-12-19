//! The names of the attempts table's columns.

use sea_query::Iden;
use store::stored::shared;

/// The names of the attempts table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttemptColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The refusal's number.
    Refusal,
    /// The refusal's pass path within the trigger's refusals (`base::Passed::passage_bytes`): no bytes for the trigger's own.
    RefusalPath,
    /// How many attempts the refusal refused since the row before.
    Count,
    /// The writer's time of the first of them.
    First,
    /// The writer's time of the last of them.
    Last,
}

impl Iden for AttemptColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Table::Attempts.name(),
            Self::Wall => shared::WALL,
            Self::Refusal => "refusal",
            Self::RefusalPath => "refusal_path",
            Self::Count => "attempt_count",
            Self::First => "first_time",
            Self::Last => "last_time",
        }
    }
}
