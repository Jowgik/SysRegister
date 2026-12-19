//! The wall root's changed path as the store holds it (docs/design.md, 4.6: "persists the changed paths once per batch";
//! section 8: "One level-tree update and one root per batch"; steps 8 and 9 of section 6: the path is persisted in the batch's
//! database transaction). One row is one node of the tree a batch changed: the transaction it is stored under, the batch's last
//! act that made a version, its level (0 for a unit's leaf, 128 for the root), its place at that level and its hash. A row is
//! written once, at the batch's commit, and never changed; the verifier recomputes every batch's path from the units' hashes and
//! names the commit whose stored path differs (`sealing::Rows`).
//!
//! The rows are derived from the units' versions and carry no leaf of their own, so the seal does not cover the table: a row
//! that is changed, removed or added shows as a path that differs from the one the sealed versions give.

use store::stored::{Lends, Reads};
use base::mark::{Lent, Read};
use std::marker::PhantomData;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Cells, Kind, Stored, shared};
use store::transaction::Column as TransactionColumn;
use sea_query::{Expr, ExprTrait, ForeignKey, Iden, Index, Table, TableCreateStatement};
use seal::refusal::Refusal as SealRefusal;
use seal::wall_root::Applied;

/// The names of the path table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PathColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction the node is stored under: the batch's last act that made a version.
    Tx,
    /// The node's level, from the leaves (0) up to the root (128).
    Level,
    /// The node's place at its level: the high bits of the ids that lead to it, 16 bytes.
    Place,
    /// The node's hash.
    Hash,
}

impl Iden for PathColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Table::WallRootNodes.name(),
            Self::Wall => shared::WALL,
            Self::Tx => shared::TX,
            Self::Level => "level",
            Self::Place => "place",
            Self::Hash => "hash",
        }
    }
}

/// The names of the path table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathConstraint {
    /// A node once for each transaction.
    Key,
    /// A path names a transaction of its wall.
    Transaction,
    /// A level is not below the leaves.
    LevelFromLeaves,
}

impl Iden for PathConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "wall_root_nodes_key",
            Self::Transaction => "wall_root_nodes_transaction",
            Self::LevelFromLeaves => "wall_root_nodes_level_from_leaves",
        }
    }
}

/// One node of the wall's tree that a batch changed, as the path table stores it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PathRow<M = Lent> {
    wall: Uuid,
    tx: Uuid,
    level: i64,
    place: u128,
    hash: [u8; 32],
    mark: PhantomData<M>,
}

impl PathRow {
    /// The rows of the path an act's batch changed, in the tree's order (lowest level first).
    ///
    /// # Errors
    /// `CountBeyondRange` when a level does not fit the store's whole number.
    pub fn made(wall: Uuid, tx: Uuid, applied: &Applied) -> Result<Vec<Self>, Refusal> {
        let mut rows = Vec::with_capacity(applied.path().len());
        for node in applied.path() {
            let level = i64::from(node.level());
            rows.push(Self { wall, tx, level, place: node.place(), hash: node.hash(), mark: PhantomData });
        }
        Ok(rows)
    }
}

impl<M> PathRow<M> {
    /// The transaction the node is stored under: the batch's last act that made a version.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The node as the store keys it: its level, its place and its hash.
    #[must_use]
    pub const fn node(&self) -> (i64, u128, [u8; 32]) {
        (self.level, self.place, self.hash)
    }
}

impl<M> Stored for PathRow<M> {
    type Mark = M;
    type Column = PathColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Outside;
    type Refusal = SealRefusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(PathColumn::Table);
        let _columns = table
            .col(Kind::Id.column(PathColumn::Wall))
            .col(Kind::Id.column(PathColumn::Tx))
            .col(Kind::Int.column(PathColumn::Level))
            .col(Kind::Bytes.column(PathColumn::Place))
            .col(Kind::Leaf.column(PathColumn::Hash));
        let _key = table.primary_key(
            Index::create()
                .name(Iden::to_string(&PathConstraint::Key))
                .col(PathColumn::Wall)
                .col(PathColumn::Tx)
                .col(PathColumn::Level)
                .col(PathColumn::Place),
        );
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&PathConstraint::Transaction))
                .from(PathColumn::Table, (PathColumn::Wall, PathColumn::Tx))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _from_leaves = table.check((PathConstraint::LevelFromLeaves, Expr::col(PathColumn::Level).gte(0)));
        table.to_owned()
    }

    fn columns() -> Vec<PathColumn> {
        vec![PathColumn::Wall, PathColumn::Tx, PathColumn::Level, PathColumn::Place, PathColumn::Hash]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Id(self.tx),
            Cell::Int(self.level),
            Cell::Bytes(self.place.to_be_bytes().to_vec()),
            Cell::Leaf(self.hash),
        ])
    }
}

impl Lends for PathRow {}

impl Reads for PathRow<Read> {
    fn read(cells: &dyn Cells<PathColumn>) -> Result<Self, SealRefusal> {
        let (wall, tx, level) = (cells.id(&PathColumn::Wall)?, cells.id(&PathColumn::Tx)?, cells.int(&PathColumn::Level)?);
        let place = cells.sixteen_bytes(&PathColumn::Place)?;
        Ok(Self {
            wall,
            tx,
            level,
            place: u128::from_be_bytes(place),
            hash: cells.leaf(&PathColumn::Hash)?,
            mark: PhantomData,
        })
    }
}
