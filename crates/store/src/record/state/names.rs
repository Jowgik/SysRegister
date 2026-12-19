//! The names the unit versions table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The names of the versions table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VersionColumn {
    /// The table.
    Table,
    /// The wall.
    Wall,
    /// The unit.
    Unit,
    /// The version, from 1.
    Version,
    /// The transaction that made it.
    Tx,
    /// When it was made.
    Time,
    /// The leaf of the unit's chain at this version.
    Leaf,
    /// The table's key: a version once for its unit.
    Key,
    /// A version names a unit of its wall.
    UnitKey,
    /// A version starts at 1.
    VersionFromOne,
}

impl Iden for VersionColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::UnitVersions.name(),
            Self::Wall => shared::WALL,
            Self::Unit => "unit_id",
            Self::Version => "version",
            Self::Tx => shared::TX,
            Self::Time => "at",
            Self::Leaf => shared::LEAF,
            Self::Key => "unit_versions_key",
            Self::UnitKey => "unit_versions_unit",
            Self::VersionFromOne => "unit_versions_version_from_one",
        }
    }
}
