//! One unit a refused move names, as the store holds it.

use crate::cause::Cause;
use crate::kind_rules::suggest::{Breaks, Suggestion};
use crate::refusal::Refusal;
use crate::refusal_units::log::LOGGED;
use crate::refusal_units::names::{RefusalUnitColumn, RefusalUnitConstraint};
use base::codec::{Part, Take};
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::refusal::Refusal as UnitRefusal;
use record::line;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use seal::row::Row as _;
use std::collections::{BTreeMap, btree_map};
use std::marker::PhantomData;
use store::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use store::transaction::Column as TransactionColumn;
use transaction::Header;

/// One unit or node a refused move names: the wall, the refusal's transaction, its line among the units named and the suggestion, which
/// holds the unit and what it breaks. Made only over the refusal's own header (`all`) or by reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalUnitRow<M = Lent> {
    wall: Uuid,
    tx: Uuid,
    line: i64,
    suggestion: Suggestion,
    mark: PhantomData<M>,
}

impl RefusalUnitRow {
    /// The rows of the refusal `header` records, one for each of `suggestions`, numbered from 1 in their order.
    ///
    /// # Errors
    /// `LineOverflow` when there are more suggestions than a line numbers.
    pub fn all<M>(header: &Header<Cause, M>, suggestions: Vec<Suggestion>) -> Result<Vec<Self>, Refusal> {
        let mut next = line::FIRST;
        let mut rows = Vec::with_capacity(suggestions.len());
        for suggestion in suggestions {
            rows.push(Self { wall: header.wall(), tx: header.id(), line: line::take(&mut next)?, suggestion, mark: PhantomData });
        }
        Ok(rows)
    }
}

impl<M> RefusalUnitRow<M> {
    /// The row's leaf in the log of the refusal units (`refusal_units::log`): the one formula over a table's name and the row's cells. The
    /// name is the commands', the table of the command the refusal answers, since the seal names no table for these rows; the row's cells
    /// are others than a command's, so no two leaves of the two are equal.
    ///
    /// # Errors
    /// The seal's refusal of the hash.
    pub fn leaf(&self) -> Result<[u8; 32], Refusal> {
        self.leaf_in(LOGGED)
    }

    /// `rows` by the refusal each belongs to, each refusal's in the order of their lines: a refusal with none has no entry.
    #[must_use]
    pub fn by_refusal(mut rows: Vec<Self>) -> BTreeMap<Uuid, Vec<Self>> {
        rows.sort_by_key(|row| (row.tx, row.line));
        let mut by_refusal: BTreeMap<Uuid, Vec<Self>> = BTreeMap::new();
        for row in rows {
            match by_refusal.entry(row.tx) {
                btree_map::Entry::Occupied(held) => held.into_mut().push(row),
                btree_map::Entry::Vacant(first) => first.insert(Vec::new()).push(row),
            }
        }
        by_refusal
    }

    /// The transaction of the refusal.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The row's place among the units the refusal names, from 1.
    #[must_use]
    pub const fn line(&self) -> i64 {
        self.line
    }

    /// The unit or the node named, with what it breaks.
    #[must_use]
    pub const fn suggestion(&self) -> &Suggestion {
        &self.suggestion
    }
}

impl<M> Stored for RefusalUnitRow<M> {
    type Mark = M;
    type Column = RefusalUnitColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Outside;
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(RefusalUnitColumn::Table);
        let _columns = table
            .col(Kind::Id.column(RefusalUnitColumn::Wall))
            .col(Kind::Id.column(RefusalUnitColumn::Tx))
            .col(Kind::Int.column(RefusalUnitColumn::Line))
            .col(Kind::Id.column(RefusalUnitColumn::Unit))
            .col(Kind::Bytes.column(RefusalUnitColumn::Breaks));
        let _key = table.primary_key(
            Index::create()
                .name(Iden::to_string(&RefusalUnitConstraint::Key))
                .col(RefusalUnitColumn::Wall)
                .col(RefusalUnitColumn::Tx)
                .col(RefusalUnitColumn::Line),
        );
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&RefusalUnitConstraint::Transaction))
                .from(RefusalUnitColumn::Table, (RefusalUnitColumn::Wall, RefusalUnitColumn::Tx))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _from_one = table.check((RefusalUnitConstraint::LineFromOne, from_first(RefusalUnitColumn::Line, line::FIRST)));
        table
    }

    fn columns() -> Vec<RefusalUnitColumn> {
        vec![RefusalUnitColumn::Wall, RefusalUnitColumn::Tx, RefusalUnitColumn::Line, RefusalUnitColumn::Unit, RefusalUnitColumn::Breaks]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let mut breaks = Vec::new();
        self.suggestion.breaks().put(&mut breaks);
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.tx), Cell::Int(self.line), Cell::Id(self.suggestion.unit()), Cell::Bytes(breaks)])
    }
}

impl Lends for RefusalUnitRow {}

impl Reads for RefusalUnitRow<Read> {
    fn read(cells: &dyn Cells<RefusalUnitColumn>) -> Result<Self, Refusal> {
        // Each cell is read in the order of `columns`, the one order a row gives its cells in (`store::stored::Row`).
        let wall = cells.id(&RefusalUnitColumn::Wall)?;
        let tx = cells.id(&RefusalUnitColumn::Tx)?;
        let line = line::parse(cells.int(&RefusalUnitColumn::Line)?)?;
        let unit = cells.id(&RefusalUnitColumn::Unit)?;
        let mut bytes = cells.bytes(&RefusalUnitColumn::Breaks)?;
        let breaks = Breaks::take(&mut bytes)?;
        bytes.end()?;
        Ok(Self { wall, tx, line, suggestion: Suggestion::of(unit, breaks), mark: PhantomData })
    }
}
