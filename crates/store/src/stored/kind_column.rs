//! Builds the column of a kind.

use crate::stored::kind::Kind;
use sea_query::{ColumnDef, Iden};

impl Kind {
    /// The one mapping from a kind to its Postgres type.
    fn typed(self, def: &mut ColumnDef) -> &mut ColumnDef {
        match self {
            Self::Id | Self::Bytes | Self::Leaf => def.binary(),
            Self::Time | Self::Int => def.big_integer(),
            Self::Flag => def.boolean(),
            Self::Text => def.text(),
        }
    }

    /// The column of this kind, named `column`, never null.
    #[must_use]
    pub fn column<C: Iden + 'static>(self, column: C) -> ColumnDef {
        let mut def = ColumnDef::new(column);
        self.typed(&mut def).not_null().to_owned()
    }

    /// The column of this kind, named `column`, that a row may leave absent: only where absence is a fact the unit states
    /// (a trigger with no custom key).
    #[must_use]
    pub fn absent_column<C: Iden + 'static>(self, column: C) -> ColumnDef {
        let mut def = ColumnDef::new(column);
        self.typed(&mut def).null().to_owned()
    }
}
