//! Builds the indexes a keyed read walks.

use crate::keyed::key::compared::Key;
use crate::record::fact::FactColumn;
use crate::record::start::StartColumn;
use sea_query::{Index, IndexColumn, IndexCreateStatement, IntoIden};

impl Key {
    /// The step that makes the facts of one attribute found in the order of their bytes, and a page of them read from the place a
    /// cursor names: the wall, the attribute, the bounded key, the unit.
    #[must_use]
    pub fn ordered_lookup() -> IndexCreateStatement {
        let own = FactColumn::Table.into_iden();
        Index::create()
            .name("facts_ordered")
            .table(FactColumn::Table)
            .col(FactColumn::Wall)
            .col(FactColumn::Attribute)
            .col(IndexColumn::from(Self::bounded_of(&own)))
            .col(FactColumn::Unit)
            .to_owned()
    }

    /// The step that makes the facts of one attribute found by the equal key of their value: the wall, the attribute and the md5
    /// of the value's bytes.
    #[must_use]
    pub fn equal_lookup() -> IndexCreateStatement {
        let own = FactColumn::Table.into_iden();
        Index::create()
            .name("facts_equal")
            .table(FactColumn::Table)
            .col(FactColumn::Wall)
            .col(FactColumn::Attribute)
            .col(IndexColumn::from(Self::equal_of(&own)))
            .to_owned()
    }

    /// The step that makes the units of one kind found by the kind: the wall, the kind and the unit, so the units of a kind are
    /// read in the order of their id and a page of them from a unit on reads only its rows.
    #[must_use]
    pub fn kind_lookup() -> IndexCreateStatement {
        Index::create()
            .name("units_by_kind")
            .table(StartColumn::Table)
            .col(StartColumn::Wall)
            .col(StartColumn::Kind)
            .col(StartColumn::Unit)
            .to_owned()
    }
}
