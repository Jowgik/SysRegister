//! The names the units table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The names of the units table: one row per unit, written once.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StartColumn {
    /// The table.
    Table,
    /// The wall.
    Wall,
    /// The unit's id.
    Unit,
    /// The transaction that started the unit.
    Tx,
    /// Whether the unit may owe (rule 4).
    Owe,
    /// Whether the unit may hold (rule 4).
    Hold,
    /// The name of the kind the unit is realized under.
    Kind,
    /// The version of that kind.
    KindVersion,
    /// The class number of the unit's own mod of its kind, absent when it has none (founder-rulings.md, 2026-11-19, "do A").
    ModClass,
    /// The body of the unit's own mod of its kind, absent when it has none.
    ModBody,
    /// The table's key: a unit once within its wall.
    Key,
}

impl Iden for StartColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Units.name(),
            Self::Wall => shared::WALL,
            Self::Unit => "id",
            Self::Tx => "start_tx_id",
            Self::Owe => "owe",
            Self::Hold => "hold",
            Self::Kind => "kind",
            Self::KindVersion => "kind_version",
            Self::ModClass => "mod_class",
            Self::ModBody => "mod_body",
            Self::Key => "units_key",
        }
    }
}
