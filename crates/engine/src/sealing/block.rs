//! A block as a row of the blocks table.

use super::block_names::{BlockColumn, BlockConstraint};
use super::sealed::Sealed;
use base::id::Uuid;
use base::leaf;
use base::mark::{Lent, Read};
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, ForeignKey, Iden, Index, Table, TableCreateStatement};
use seal::block::{Block, Entry, Previous};
use seal::refusal::Refusal as SealRefusal;
use seal::sequence;
use seal::table::Table as SealTable;
use std::collections::BTreeMap;
use std::marker::PhantomData;
use store::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use store::stored::from_first;
use store::transaction::Column as TransactionColumn;

/// A block as the blocks table stores it: its wall, its number, the act or repeat it seals, the head before and its own, the wall's root after it, and
/// for each sealed table a count and a root, absent in the columns of a table the commit wrote no row of. The table an
/// entry is for is the pair of columns it is written in; nothing is read back by a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) sequence: i64,
    pub(super) sealed: Sealed,
    pub(super) previous: Previous,
    pub(super) head: [u8; 32],
    pub(super) wall_root: [u8; 32],
    pub(super) entries: BTreeMap<SealTable, Entry>,
    mark: PhantomData<M>,
}

impl BlockRow {
    pub(super) fn of(block: &Block, sealed: Sealed) -> Self {
        Self { wall: block.wall(), sequence: block.sequence(), sealed, previous: block.previous(), head: block.head(), wall_root: block.wall_root(), entries: block.entries().clone(), mark: PhantomData }
    }
}

impl<M> BlockRow<M> {

    /// The commit's number in its wall.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// What the block seals.
    #[must_use]
    pub fn sealed(&self) -> Sealed {
        self.sealed.clone()
    }

    /// What the block holds for each sealed table the commit wrote in, in ascending order of the table.
    #[must_use]
    pub const fn entries(&self) -> &BTreeMap<SealTable, Entry> {
        &self.entries
    }

    /// The block's head.
    #[must_use]
    pub const fn head(&self) -> [u8; 32] {
        self.head
    }

    /// The wall's root the block was sealed under: the root after the batch of its commit.
    #[must_use]
    pub const fn wall_root(&self) -> [u8; 32] {
        self.wall_root
    }
}

impl<M> Stored for BlockRow<M> {
    type Mark = M;
    type Column = BlockColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Outside;
    type Refusal = SealRefusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(BlockColumn::Table);
        let _columns = table
            .col(Kind::Id.column(BlockColumn::Wall))
            .col(Kind::Int.column(BlockColumn::Sequence))
            .col(Kind::Id.absent_column(BlockColumn::Tx))
            .col(Kind::Id.absent_column(BlockColumn::Repeat))
            .col(Kind::Leaf.absent_column(BlockColumn::Previous))
            .col(Kind::Leaf.column(BlockColumn::Head))
            .col(Kind::Leaf.column(BlockColumn::WallRoot));
        for sealed in SealTable::each() {
            let _entry = table
                .col(Kind::Int.absent_column(BlockColumn::Count(sealed.clone())))
                .col(Kind::Leaf.absent_column(BlockColumn::Root(sealed)));
        }
        let _key = table
            .primary_key(Index::create().name(Iden::to_string(&BlockConstraint::Key)).col(BlockColumn::Wall).col(BlockColumn::Sequence));
        let _once = table.index(
            Index::create()
                .unique()
                .name(Iden::to_string(&BlockConstraint::TransactionOnce))
                .col(BlockColumn::Wall)
                .col(BlockColumn::Tx),
        );
        let _repeat_once = table.index(
            Index::create()
                .unique()
                .name(Iden::to_string(&BlockConstraint::RepeatOnce))
                .col(BlockColumn::Wall)
                .col(BlockColumn::Repeat),
        );
        let _one = table.check((BlockConstraint::SealsOne, Expr::col(BlockColumn::Tx).is_null().eq(Expr::col(BlockColumn::Repeat).is_not_null())));
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&BlockConstraint::Transaction))
                .from(BlockColumn::Table, (BlockColumn::Wall, BlockColumn::Tx))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _from_one = table.check((BlockConstraint::SequenceFromOne, from_first(BlockColumn::Sequence, sequence::FIRST)));
        let first = Expr::col(BlockColumn::Sequence).eq(sequence::FIRST);
        let _coherent = table.check((
            BlockConstraint::PreviousExactlyAfterTheFirst,
            first.eq(Expr::col(BlockColumn::Previous).is_null()),
        ));
        let written = SealTable::each().fold(Expr::val(false), |any, sealed| any.or(Expr::col(BlockColumn::Count(sealed)).is_not_null()));
        let _any = table.check((BlockConstraint::AnyEntry, written));
        for sealed in SealTable::each() {
            let _whole = table.check((
                BlockConstraint::EntryWhole(sealed.clone()),
                Expr::col(BlockColumn::Count(sealed.clone())).is_null().eq(Expr::col(BlockColumn::Root(sealed.clone())).is_null()),
            ));
            let _positive = table.check((BlockConstraint::CountPositive(sealed.clone()), from_first(BlockColumn::Count(sealed), seal::count::LEAST)));
        }
        table.to_owned()
    }

    fn columns() -> Vec<BlockColumn> {
        let mut columns = vec![BlockColumn::Wall, BlockColumn::Sequence, BlockColumn::Tx, BlockColumn::Repeat, BlockColumn::Previous, BlockColumn::Head, BlockColumn::WallRoot];
        for sealed in SealTable::each() {
            columns.push(BlockColumn::Count(sealed.clone()));
            columns.push(BlockColumn::Root(sealed));
        }
        columns
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let previous = match self.previous {
            Previous::First => Cell::Absent(Kind::Leaf),
            Previous::After(head) => Cell::Bytes(head.to_vec()),
        };
        let (tx, repeat) = match self.sealed {
            Sealed::Act(transaction) => (Cell::Id(transaction), Cell::Absent(Kind::Id)),
            Sealed::Repeat(trigger) => (Cell::Absent(Kind::Id), Cell::Id(trigger)),
        };
        let mut cells = vec![
            Cell::Id(self.wall),
            Cell::Int(self.sequence),
            tx,
            repeat,
            previous,
            Cell::Bytes(self.head.to_vec()),
            Cell::Bytes(self.wall_root.to_vec()),
        ];
        for sealed in SealTable::each() {
            match self.entries.get(&sealed) {
                Some(entry) => {
                    cells.push(Cell::Int(entry.count()));
                    cells.push(Cell::Bytes(entry.root().to_vec()));
                }
                None => {
                    cells.push(Cell::Absent(Kind::Int));
                    cells.push(Cell::Absent(Kind::Leaf));
                }
            }
        }
        Ok(cells)
    }
}

impl Lends for BlockRow {}

impl Reads for BlockRow<Read> {
    fn read(cells: &dyn Cells<BlockColumn>) -> Result<Self, SealRefusal> {
        let wall = cells.id(&BlockColumn::Wall)?;
        let sequence = sequence::parse(cells.int(&BlockColumn::Sequence)?)?;
        let sealed = match (cells.id_or_absent(&BlockColumn::Tx)?, cells.id_or_absent(&BlockColumn::Repeat)?) {
            (Some(transaction), None) => Sealed::Act(transaction),
            (None, Some(trigger)) => Sealed::Repeat(trigger),
            (Some(_), Some(_)) | (None, None) => return Err(SealRefusal::BlockSealsNotOne),
        };
        let previous = match cells.bytes_or_absent(&BlockColumn::Previous)? {
            None => Previous::First,
            Some(bytes) => Previous::After(leaf::parse(bytes)?),
        };
        let head = leaf::parse(cells.bytes(&BlockColumn::Head)?)?;
        let wall_root = leaf::parse(cells.bytes(&BlockColumn::WallRoot)?)?;
        let mut entries = BTreeMap::new();
        for sealed in SealTable::each() {
            match (cells.int_or_absent(&BlockColumn::Count(sealed.clone()))?, cells.leaf_or_absent(&BlockColumn::Root(sealed.clone()))?) {
                (Some(count), Some(root)) => {
                    let _first = entries.insert(sealed, Entry::of(count, root)?);
                }
                (None, None) => {}
                (Some(_), None) | (None, Some(_)) => return Err(SealRefusal::EntryNotWhole),
            }
        }
        Ok(Self { wall, sequence, sealed, previous, head, wall_root, entries, mark: PhantomData })
    }
}
