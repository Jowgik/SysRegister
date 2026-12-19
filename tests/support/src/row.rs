//! A stored row as the store would hand it back, column by column, read through the units' own `Cells` contract with no
//! database, so a check can tamper with one cell and read the row again; and the checks of a refusal by its exact variant.

use base::id::Uuid;
use base::refusal::Refusal;
use sea_query::Iden;
use std::marker::PhantomData;
use store::stored::{Cell, Cells, Kind, Stored};

/// How a reader takes a cell stated absent: as absent of the kind it reads only, or as absent whatever kind it states.
pub trait Absence {
    /// Whether `cell`, read as `kind`, is stated absent.
    ///
    /// # Errors
    /// A kind mismatch, for a cell stated absent of another kind where the reader takes the kind.
    fn absent(cell: &Cell, kind: Kind) -> Result<bool, Refusal>;
}

/// A cell stated absent is absent only as its own kind: an absent cell of another kind is a kind mismatch.
#[derive(Debug, Clone)]
pub struct Strict;

/// A cell stated absent is absent whatever kind it states.
#[derive(Debug, Clone)]
pub struct Loose;

/// As `Strict`, but a text read takes a cell stated absent of any kind as absent.
#[derive(Debug, Clone)]
pub struct LooseText;

impl Absence for Strict {
    fn absent(cell: &Cell, kind: Kind) -> Result<bool, Refusal> {
        match cell {
            Cell::Absent(held) if *held == kind => Ok(true),
            Cell::Absent(_) => Err(Refusal::StoredKindMismatch),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => Ok(false),
        }
    }
}

impl Absence for Loose {
    fn absent(cell: &Cell, _kind: Kind) -> Result<bool, Refusal> {
        Ok(matches!(cell, Cell::Absent(_)))
    }
}

impl Absence for LooseText {
    fn absent(cell: &Cell, kind: Kind) -> Result<bool, Refusal> {
        if kind == Kind::Text { Loose::absent(cell, kind) } else { Strict::absent(cell, kind) }
    }
}

/// A row as the store would hand it back: each column, by name, with its cell, read as `A` takes an absent cell.
#[derive(Debug, Clone)]
pub struct Row<A: Absence = Strict> {
    cells: Vec<(String, Cell)>,
    absence: PhantomData<A>,
}

impl<A: Absence> Row<A> {
    /// The cells `row` writes, each by its column's name.
    ///
    /// # Errors
    /// The row's refusal to make its cells, or a count of cells that is not its count of columns.
    pub fn of<S: Stored>(row: &S) -> Result<Self, String> {
        let cells = row.cells().map_err(|refusal| format!("cells refused: {refusal:?}"))?;
        let names: Vec<String> = S::columns().iter().map(|column| column.unquoted().to_owned()).collect();
        if names.len() != cells.len() {
            return Err(format!("{} columns and {} cells", names.len(), cells.len()));
        }
        Ok(Self { cells: names.into_iter().zip(cells).collect(), absence: PhantomData })
    }

    /// The cell of `column`.
    ///
    /// # Errors
    /// `StoredColumnMissing` when the row has no such column.
    pub fn cell(&self, column: &dyn Iden) -> Result<&Cell, Refusal> {
        let name = column.unquoted();
        self.cells.iter().find(|(held, _cell)| held == name).map(|(_held, cell)| cell).ok_or(Refusal::StoredColumnMissing)
    }

    /// The cell of the column named `name`.
    ///
    /// # Errors
    /// When the row has no such column.
    pub fn named(&self, name: &str) -> Result<&Cell, String> {
        self.cells.iter().find(|(held, _cell)| held == name).map(|(_held, cell)| cell).ok_or_else(|| format!("no column {name}"))
    }

    /// The cell of the column named `name` replaced by `cell`.
    ///
    /// # Errors
    /// When the row has no such column.
    pub fn replace(&mut self, name: &str, cell: Cell) -> Result<(), String> {
        let slot = self.cells.iter_mut().find(|(held, _cell)| held == name).ok_or_else(|| format!("no column {name}"))?;
        slot.1 = cell;
        Ok(())
    }

    /// The cell of `column` replaced by `cell`.
    ///
    /// # Errors
    /// When the row has no such column.
    pub fn set(&mut self, column: &dyn Iden, cell: Cell) -> Result<(), String> {
        self.replace(column.unquoted(), cell)
    }

    /// The row with no column `column`.
    #[must_use]
    pub fn without(self, column: &dyn Iden) -> Self {
        let name = column.unquoted();
        Self { cells: self.cells.into_iter().filter(|(named, _cell)| named != name).collect(), absence: PhantomData }
    }

    /// The row with `cell` in `column`.
    #[must_use]
    pub fn with(self, column: &dyn Iden, cell: Cell) -> Self {
        let name = column.unquoted();
        Self { cells: self.cells.into_iter().map(|(named, was)| if named == name { (named, cell.clone()) } else { (named, was) }).collect(), absence: PhantomData }
    }

    fn absent(&self, column: &dyn Iden, kind: Kind) -> Result<bool, Refusal> {
        A::absent(self.cell(column)?, kind)
    }
}

impl<A: Absence, C: Iden> Cells<C> for Row<A> {
    fn id(&self, column: &C) -> Result<Uuid, Refusal> {
        match self.cell(column)? {
            Cell::Id(id) => Ok(*id),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn time(&self, column: &C) -> Result<i64, Refusal> {
        match self.cell(column)? {
            Cell::Time(time) => Ok(*time),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Id(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn int(&self, column: &C) -> Result<i64, Refusal> {
        match self.cell(column)? {
            Cell::Int(number) => Ok(*number),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Id(_) | Cell::Time(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn flag(&self, column: &C) -> Result<bool, Refusal> {
        match self.cell(column)? {
            Cell::Flag(flag) => Ok(*flag),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn text(&self, column: &C) -> Result<&str, Refusal> {
        match self.cell(column)? {
            Cell::Text(text) => Ok(text.as_str()),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Bytes(_) | Cell::Leaf(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn bytes(&self, column: &C) -> Result<&[u8], Refusal> {
        match self.cell(column)? {
            Cell::Bytes(bytes) => Ok(bytes.as_slice()),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Leaf(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn leaf(&self, column: &C) -> Result<[u8; 32], Refusal> {
        match self.cell(column)? {
            Cell::Leaf(leaf) => Ok(*leaf),
            Cell::Absent(_) => Err(Refusal::StoredNull),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) => Err(Refusal::StoredKindMismatch),
        }
    }

    fn id_or_absent(&self, column: &C) -> Result<Option<Uuid>, Refusal> {
        if self.absent(column, Kind::Id)? { Ok(None) } else { self.id(column).map(Some) }
    }

    fn time_or_absent(&self, column: &C) -> Result<Option<i64>, Refusal> {
        if self.absent(column, Kind::Time)? { Ok(None) } else { self.time(column).map(Some) }
    }

    fn int_or_absent(&self, column: &C) -> Result<Option<i64>, Refusal> {
        if self.absent(column, Kind::Int)? { Ok(None) } else { self.int(column).map(Some) }
    }

    fn flag_or_absent(&self, column: &C) -> Result<Option<bool>, Refusal> {
        if self.absent(column, Kind::Flag)? { Ok(None) } else { self.flag(column).map(Some) }
    }

    fn text_or_absent(&self, column: &C) -> Result<Option<&str>, Refusal> {
        if self.absent(column, Kind::Text)? { Ok(None) } else { self.text(column).map(Some) }
    }

    fn bytes_or_absent(&self, column: &C) -> Result<Option<&[u8]>, Refusal> {
        if self.absent(column, Kind::Bytes)? { Ok(None) } else { self.bytes(column).map(Some) }
    }

    fn leaf_or_absent(&self, column: &C) -> Result<Option<[u8; 32]>, Refusal> {
        if self.absent(column, Kind::Leaf)? { Ok(None) } else { self.leaf(column).map(Some) }
    }
}

/// The one column of a `Celled` row: it names no table's column, so the row is in no table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CelledColumn {
    /// The row's cells, stated whole.
    Cells,
}

impl Iden for CelledColumn {
    fn unquoted(&self) -> &str {
        "cells"
    }
}

/// A row of exactly the cells it is made of, in no table and outside the seal: what a check of a row's leaf
/// (`seal::row::Row::leaf_in`) reads over any cells it states.
#[derive(Debug, Clone)]
pub struct Celled {
    cells: Vec<Cell>,
}

impl Celled {
    /// The row of `cells`.
    #[must_use]
    pub const fn of(cells: Vec<Cell>) -> Self {
        Self { cells }
    }
}

impl Stored for Celled {
    type Mark = base::mark::Read;
    type Refusal = Refusal;
    type Column = CelledColumn;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;

    fn table() -> sea_query::TableCreateStatement {
        sea_query::Table::create().to_owned()
    }

    fn columns() -> Vec<CelledColumn> {
        vec![CelledColumn::Cells]
    }

    fn cells(&self) -> Result<Vec<Cell>, Refusal> {
        Ok(self.cells.clone())
    }
}

/// A refusal with its code: what the checks of a refusal name it by.
pub trait Coded: PartialEq + std::fmt::Debug {
    /// The refusal's code.
    fn code(&self) -> &'static str;
}

macro_rules! coded {
    ($($refusal:ty),+ $(,)?) => {
        $(impl Coded for $refusal {
            fn code(&self) -> &'static str {
                <$refusal>::code(self)
            }
        })+
    };
}

coded!(Refusal, seal::refusal::Refusal, record::refusal::Refusal, engine::declaration::refusal::Refusal, engine::declaration::refusal::FactRefusal, action::refusal::Refusal, node::refusal::Refusal, transaction::refusal::Refusal, trigger::refusal::Refusal);

/// `got` must be refused with exactly `refusal`.
///
/// # Errors
/// What was got instead.
pub fn want<T: std::fmt::Debug, R: Coded>(what: &str, got: Result<T, R>, refusal: R) -> Result<(), String> {
    match got {
        Err(found) if found == refusal => Ok(()),
        other => Err(format!("{what}: want {refusal:?} ({}), got {other:?}", refusal.code())),
    }
}

/// `got` must be refused with exactly `refusal`, whose code is `code`.
///
/// # Errors
/// What was got instead.
pub fn want_coded<T: std::fmt::Debug, R: Coded>(what: &str, got: Result<T, R>, refusal: R, code: &str) -> Result<(), String> {
    match got {
        Err(found) if found == refusal && found.code() == code => Ok(()),
        other => Err(format!("{what}: want {refusal:?} ({code}), got {other:?}")),
    }
}

/// `got` must be made: its refusal, with its code, is the failure.
///
/// # Errors
/// The refusal, shown with its code.
pub fn good<T, R: Coded>(what: &str, got: Result<T, R>) -> Result<T, String> {
    got.map_err(|r| format!("{what}: refused {r:?} ({})", r.code()))
}

/// The rows a version made, as the store reads them back.
#[must_use]
pub fn stored_rows(rows: record::state::Changes) -> Vec<record::state::Change<base::mark::Read>> {
    let (facts, holdings) = rows.into_rows();
    facts.iter().map(|fact| record::state::Change::Fact(fact.kept())).chain(holdings.iter().map(|holding| record::state::Change::Holding(holding.kept()))).collect()
}

/// The leaf of each of `versions`, in their order.
#[must_use]
pub fn leaves(versions: &[record::state::Version]) -> Vec<[u8; 32]> {
    versions.iter().map(record::state::Version::leaf).collect()
}
