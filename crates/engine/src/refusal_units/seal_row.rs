//! One block of the log of the refusal units, as the store holds it.

use crate::refusal::Refusal;
use crate::refusal_units::log::LOGGED;
use crate::refusal_units::seal_names::{RefusalSealColumn, RefusalSealConstraint};
use base::id::Uuid;
use base::leaf;
use base::mark::{Lent, Read};
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, ForeignKey, Iden, Index, Table, TableCreateStatement};
use seal::block::{Block, Entry, Previous, Stored as StoredBlock};
use seal::refusal::Refusal as SealRefusal;
use seal::sequence;
use std::marker::PhantomData;
use store::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use store::transaction::Column as TransactionColumn;

/// One block of a wall's log: its number, the refusal whose units it seals, the head before and its own, the wall's root after the
/// refusal's batch, and the count and root of the units' leaves. Made only from a block the log's tip sealed (`of`) or by reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalSealRow<M = Lent> {
    wall: Uuid,
    number: i64,
    tx: Uuid,
    previous: Previous,
    head: [u8; 32],
    wall_root: [u8; 32],
    units: Entry,
    mark: PhantomData<M>,
}

impl RefusalSealRow {
    /// The row of `block`, which seals the units the refusal `tx` of `wall` names.
    ///
    /// # Errors
    /// `BlockWithoutEntries` for a block that counts no unit.
    pub(crate) fn of(wall: Uuid, tx: Uuid, block: &Block) -> Result<Self, SealRefusal> {
        let units = block.entry(&LOGGED).cloned().ok_or(SealRefusal::BlockWithoutEntries)?;
        Ok(Self { wall, number: block.sequence(), tx, previous: block.previous(), head: block.head(), wall_root: block.wall_root(), units, mark: PhantomData })
    }
}

impl<M> RefusalSealRow<M> {
    /// The row's number in the wall's log.
    #[must_use]
    pub const fn number(&self) -> i64 {
        self.number
    }

    /// The refusal whose units the row seals.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The row's head.
    #[must_use]
    pub const fn head(&self) -> [u8; 32] {
        self.head
    }

    /// The block the row stores, of the log `log`: its head as stored, unchecked.
    ///
    /// # Errors
    /// The seal's refusal of a stored block.
    pub(crate) fn block(&self, log: Uuid) -> Result<StoredBlock, SealRefusal> {
        StoredBlock::parse(log, self.number, self.previous.clone(), self.wall_root, vec![(LOGGED, self.units.clone())], self.head)
    }
}

impl<M> Stored for RefusalSealRow<M> {
    type Mark = M;
    type Column = RefusalSealColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Outside;
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(RefusalSealColumn::Table);
        let _columns = table
            .col(Kind::Id.column(RefusalSealColumn::Wall))
            .col(Kind::Int.column(RefusalSealColumn::Number))
            .col(Kind::Id.column(RefusalSealColumn::Tx))
            .col(Kind::Leaf.absent_column(RefusalSealColumn::Previous))
            .col(Kind::Leaf.column(RefusalSealColumn::Head))
            .col(Kind::Leaf.column(RefusalSealColumn::WallRoot))
            .col(Kind::Int.column(RefusalSealColumn::Units))
            .col(Kind::Leaf.column(RefusalSealColumn::UnitsRoot));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&RefusalSealConstraint::Key)).col(RefusalSealColumn::Wall).col(RefusalSealColumn::Number));
        let _once = table.index(Index::create().unique().name(Iden::to_string(&RefusalSealConstraint::TransactionOnce)).col(RefusalSealColumn::Wall).col(RefusalSealColumn::Tx));
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&RefusalSealConstraint::Transaction))
                .from(RefusalSealColumn::Table, (RefusalSealColumn::Wall, RefusalSealColumn::Tx))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _from_one = table.check((RefusalSealConstraint::NumberFromOne, from_first(RefusalSealColumn::Number, sequence::FIRST)));
        let first = Expr::col(RefusalSealColumn::Number).eq(sequence::FIRST);
        let _coherent = table.check((RefusalSealConstraint::PreviousExactlyAfterTheFirst, first.eq(Expr::col(RefusalSealColumn::Previous).is_null())));
        let _positive = table.check((RefusalSealConstraint::UnitsPositive, from_first(RefusalSealColumn::Units, seal::count::LEAST)));
        table
    }

    fn columns() -> Vec<RefusalSealColumn> {
        vec![
            RefusalSealColumn::Wall,
            RefusalSealColumn::Number,
            RefusalSealColumn::Tx,
            RefusalSealColumn::Previous,
            RefusalSealColumn::Head,
            RefusalSealColumn::WallRoot,
            RefusalSealColumn::Units,
            RefusalSealColumn::UnitsRoot,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let previous = match self.previous {
            Previous::First => Cell::Absent(Kind::Leaf),
            Previous::After(head) => Cell::Bytes(head.to_vec()),
        };
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Int(self.number),
            Cell::Id(self.tx),
            previous,
            Cell::Bytes(self.head.to_vec()),
            Cell::Bytes(self.wall_root.to_vec()),
            Cell::Int(self.units.count()),
            Cell::Bytes(self.units.root().to_vec()),
        ])
    }
}

impl Lends for RefusalSealRow {}

impl Reads for RefusalSealRow<Read> {
    fn read(cells: &dyn Cells<RefusalSealColumn>) -> Result<Self, Refusal> {
        // Each cell is read in the order of `columns`, the one order a row gives its cells in (`store::stored::Row`).
        let wall = cells.id(&RefusalSealColumn::Wall)?;
        let number = sequence::parse(cells.int(&RefusalSealColumn::Number)?)?;
        let tx = cells.id(&RefusalSealColumn::Tx)?;
        let previous = match cells.bytes_or_absent(&RefusalSealColumn::Previous)? {
            None => Previous::First,
            Some(bytes) => Previous::After(leaf::parse(bytes)?),
        };
        Ok(Self {
            wall,
            number,
            tx,
            previous,
            head: leaf::parse(cells.bytes(&RefusalSealColumn::Head)?)?,
            wall_root: leaf::parse(cells.bytes(&RefusalSealColumn::WallRoot)?)?,
            units: Entry::of(cells.int(&RefusalSealColumn::Units)?, leaf::parse(cells.bytes(&RefusalSealColumn::UnitsRoot)?)?)?,
            mark: PhantomData,
        })
    }
}
