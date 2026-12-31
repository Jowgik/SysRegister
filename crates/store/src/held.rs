//! The table of one atom's facts (founder-rulings.md#atoms-and-units, "Do C."): the trigger, the action and the transaction each
//! name their own table once; its shape, its cells and its reading are written once, here.

use crate::stored::{Cell, Cells, Kind, fact_type_known};
use base::fact::Fact;
use base::fact::FactType;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

/// The names of the table of one atom's facts, and the atom's table it hangs from. Each of the trigger, the action and the
/// transaction names its own table once; the shape of the table, its cells and its reading are written once, here, and what
/// its row does by `stored!`.
pub trait FactTable: Iden + Clone + PartialEq + 'static {
    /// The names of the table's keys and checks.
    type Constraint: Iden + Clone + 'static;
    /// The names of the atom's own table.
    type Atom: Iden + Clone + 'static;
    /// The refusal a row is read back with: the atom's own.
    type Refusal: From<UnitRefusal> + std::fmt::Debug;
    /// The table.
    const TABLE: Self;
    /// The wall.
    const WALL: Self;
    /// The atom the fact belongs to.
    const HOLDER: Self;
    /// The attribute.
    const ATTRIBUTE: Self;
    /// The number of the fact's type.
    const FACT_TYPE: Self;
    /// The value's bytes.
    const VALUE: Self;
    /// The key: an attribute once in its atom.
    const KEY: Self::Constraint;
    /// The reference: a fact's atom exists.
    const HELD: Self::Constraint;
    /// The check: the fact type is one of the six.
    const TYPE_KNOWN: Self::Constraint;
    /// The atom's table.
    const ATOM_TABLE: Self::Atom;
    /// The atom's wall.
    const ATOM_WALL: Self::Atom;
    /// The atom's id.
    const ATOM_ID: Self::Atom;

    /// The table of an atom's facts, built from its names: the wall, the atom and the attribute as the key, the atom's own row as
    /// the reference, the type number checked to be one of the six. Written once for the trigger, the action and the transaction.
    fn table() -> TableCreateStatement
        where
            Self: Sized,
        {
        Table::create()
            .table(Self::TABLE)
            .col(Kind::Id.column(Self::WALL))
            .col(Kind::Id.column(Self::HOLDER))
            .col(Kind::Id.column(Self::ATTRIBUTE))
            .col(Kind::Int.column(Self::FACT_TYPE))
            .col(Kind::Bytes.column(Self::VALUE))
            .primary_key(Index::create().name(Iden::to_string(&Self::KEY)).col(Self::WALL).col(Self::HOLDER).col(Self::ATTRIBUTE))
            .foreign_key(
                ForeignKey::create()
                    .name(Iden::to_string(&Self::HELD))
                    .from(Self::TABLE, (Self::WALL, Self::HOLDER))
                    .to(Self::ATOM_TABLE, (Self::ATOM_WALL, Self::ATOM_ID)),
            )
            .check((Self::TYPE_KNOWN, fact_type_known(Self::FACT_TYPE)))
            .to_owned()
    }

    /// The columns of an atom's facts table, in the order of `cells`.
    #[must_use]
    fn columns() -> Vec<Self>
        where
            Self: Sized,
        {
        vec![Self::WALL, Self::HOLDER, Self::ATTRIBUTE, Self::FACT_TYPE, Self::VALUE]
    }

    /// The cells of the fact `fact` of the atom `holder` in `wall`, in the order of `columns`.
    #[must_use]
    fn cells(wall: Uuid, holder: Uuid, fact: &Fact) -> Vec<Cell>
        where
            Self: Sized,
        {
        vec![Cell::Id(wall), Cell::Id(holder), Cell::Id(fact.attribute()), Cell::Int(fact.fact_type().number()), Cell::Bytes(fact.encode())]
    }

    /// A row of an atom's facts table read back, its cells in the order of `columns`: its wall, its atom and its fact, each
    /// through its own parser.
    ///
    /// # Errors
    /// The atom's refusal: a column missing, null or of another kind, a type number no type has, bytes not of the type.
    fn read(cells: &dyn Cells<Self>) -> Result<(Uuid, Uuid, Fact), Self::Refusal>
        where
            Self: Sized,
        {
        let (wall, holder, attribute) = (cells.id(&Self::WALL)?, cells.id(&Self::HOLDER)?, cells.id(&Self::ATTRIBUTE)?);
        let fact_type = FactType::from_number(cells.int(&Self::FACT_TYPE)?)?;
        let fact = Fact::stored(attribute, &fact_type, cells.bytes(&Self::VALUE)?)?;
        Ok((wall, holder, fact))
    }
}

/// How a row of an atom's facts table is stored, written once for the trigger, the action and the transaction: `$row` is the
/// row, stored in the table named by `$column`, and `$holder` names the accessor of the atom it belongs to; `$table` is its
/// sealed table (`crate::table::Table`) and `$key` the column of the key a commit reaches it by.
macro_rules! stored {
    ($row:ident, $column:ident, $holder:ident, $table:ident, $key:ident) => {
        impl<M> $crate::stored::Reaches for $row<'_, M> {
            const REACH: $crate::stored::Reach<Self::Column> =
                $crate::stored::Reach::of($crate::table::Table::$table, $column::Wall, $column::$key, $crate::stored::Cover::Leaf, $crate::stored::Keep::Nothing);
        }

        impl<M> $crate::stored::Stored for $row<'_, M> {
            type Mark = M;
            type Column = $column;
            const SEALING: $crate::stored::Sealing<Self::Column> = $crate::stored::Sealing::Reached(<Self as $crate::stored::Reaches>::REACH);
            type Refusal = <$column as $crate::held::FactTable>::Refusal;

            fn table() -> ::sea_query::TableCreateStatement {
                <$column as $crate::held::FactTable>::table()
            }

            fn columns() -> Vec<$column> {
                <$column as $crate::held::FactTable>::columns()
            }

            fn cells(&self) -> Result<Vec<$crate::stored::Cell>, ::base::refusal::Refusal> {
                Ok(<$column as $crate::held::FactTable>::cells(self.wall(), self.$holder(), self.fact()))
            }
        }

        impl $crate::stored::Lends for $row<'_> {}

        impl $crate::stored::Reads for $row<'_, ::base::mark::Read> {
            fn read(cells: &dyn $crate::stored::Cells<$column>) -> Result<Self, Self::Refusal> {
                let (wall, holder, fact) = <$column as $crate::held::FactTable>::read(cells)?;
                Ok(Self::stored(wall, holder, fact))
            }
        }
    };
}

pub(crate) use stored;
