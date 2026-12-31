//! An act's node as a row of the act nodes table.


crate::schema!(ActNodes = 1 => "act_nodes" => "The act nodes table: what each act's node records of the act (the operation it called, the level it entered by)."; step ActNodes = 36, Record, Compatible, "act nodes", || Statement::Create(Box::new(tagged(<ActNodeRow<crate::cause::Cause>>::table()))));

use crate::action::node::names::{Column, Constraint};
use crate::grant::Column as GrantColumn;
use crate::node::Column as NodeColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::transaction::Column as TransactionColumn;
use action::node::{Row, Used};
use action::operation::{Called, Level, Operation};
use action::refusal::Refusal;
use base::codec::{Put as _, Take as _};
use base::id::Uuid;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use std::collections::BTreeSet;
use transaction::outcome::Cause;

/// The case number of a mixed act's combined set in the row's bytes column: the operations and the grants used.
const SET_CASE: i64 = 1;
/// The case number of a single operation's multiple grants in the row's bytes column.
const GRANTS_CASE: i64 = 2;

/// The operations of a mixed act, as a count then each operation's number in ascending order.
fn put_operations(operations: &BTreeSet<Operation>, out: &mut Vec<u8>) {
    out.count(operations.len());
    for operation in operations {
        out.number(operation.number());
    }
}

/// The grant nodes used, as a count then each id in ascending order.
fn put_grants(grants: &BTreeSet<Uuid>, out: &mut Vec<u8>) {
    out.count(grants.len());
    for grant in grants {
        out.id(*grant);
    }
}

/// A mixed act's operations read back: two or more known operations in ascending order.
fn take_operations(input: &mut &[u8]) -> Result<BTreeSet<Operation>, Refusal> {
    let count = input.count().map_err(Refusal::Unit)?;
    let mut operations = BTreeSet::new();
    let mut previous: Option<i64> = None;
    for _ in 0..count {
        let number = input.number().map_err(Refusal::Unit)?;
        let operation = Operation::from_number(number)?;
        if let Some(before) = previous
            && operation.number() <= before
        {
            return Err(Refusal::CalledOperationsMalformed);
        }
        previous = Some(operation.number());
        let _new = operations.insert(operation);
    }
    if operations.len() < 2 {
        return Err(Refusal::CalledOperationsMalformed);
    }
    Ok(operations)
}

/// The grant nodes read back: unique ids.
fn take_grants(input: &mut &[u8]) -> Result<BTreeSet<Uuid>, Refusal> {
    let count = input.count().map_err(Refusal::Unit)?;
    let mut grants = BTreeSet::new();
    for _ in 0..count {
        let grant = input.id().map_err(Refusal::Unit)?;
        if !grants.insert(grant) {
            return Err(Refusal::UsedMalformed);
        }
    }
    Ok(grants)
}

/// The combined payload of a mixed act: case, operations, then grants.
fn encode_set(operations: &BTreeSet<Operation>, grants: &BTreeSet<Uuid>) -> Vec<u8> {
    let mut out = Vec::new();
    out.number(SET_CASE);
    put_operations(operations, &mut out);
    put_grants(grants, &mut out);
    out
}

/// The payload of a single operation with more than one grant: case, then grants.
fn encode_grants(grants: &BTreeSet<Uuid>) -> Vec<u8> {
    let mut out = Vec::new();
    out.number(GRANTS_CASE);
    put_grants(grants, &mut out);
    out
}

/// What the combined payload of a mixed act holds.
#[derive(Debug)]
pub struct MixedSet {
    operations: BTreeSet<Operation>,
    grants: BTreeSet<Uuid>,
}

/// A combined mixed payload read back: its operations and its grants.
fn decode_set(bytes: &[u8]) -> Result<MixedSet, Refusal> {
    let mut input = bytes;
    if input.number().map_err(Refusal::Unit)? != SET_CASE {
        return Err(Refusal::Unit(UnitRefusal::BodyMalformed));
    }
    let operations = take_operations(&mut input)?;
    let grants = take_grants(&mut input)?;
    input.end().map_err(Refusal::Unit)?;
    Ok(MixedSet { operations, grants })
}

/// A single operation's grants payload read back.
fn decode_grants(bytes: &[u8]) -> Result<BTreeSet<Uuid>, Refusal> {
    let mut input = bytes;
    if input.number().map_err(Refusal::Unit)? != GRANTS_CASE {
        return Err(Refusal::Unit(UnitRefusal::BodyMalformed));
    }
    let grants = take_grants(&mut input)?;
    input.end().map_err(Refusal::Unit)?;
    Ok(grants)
}

impl<C: Cause, M> crate::stored::Reaches for Row<C, M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::ActNodes, Column::Wall, Column::Transaction, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<C: Cause, M> Stored for Row<C, M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Node))
            .col(Kind::Id.column(Column::Transaction))
            .col(Kind::Int.absent_column(Column::Operation))
            .col(Kind::Int.column(Column::Level))
            .col(Kind::Id.absent_column(Column::Grant))
            .col(Kind::Int.absent_column(Column::Unheld))
            .col(Kind::Bytes.absent_column(Column::UnheldPath));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Node));
        let _once = table.index(
            Index::create().name(Iden::to_string(&Constraint::OncePerTransaction)).unique().col(Column::Wall).col(Column::Transaction),
        );
        let _node = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Node))
                .from(Column::Table, (Column::Wall, Column::Node))
                .to(NodeColumn::Table, (NodeColumn::Wall, NodeColumn::Id)),
        );
        let _transaction = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Transaction))
                .from(Column::Table, (Column::Wall, Column::Transaction))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _grant = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Grant))
                .from(Column::Table, (Column::Wall, Column::Grant))
                .to(GrantColumn::Table, (GrantColumn::Wall, GrantColumn::Node)),
        );
        table
    }

    fn columns() -> Vec<Column> {
        vec![Column::Wall, Column::Node, Column::Transaction, Column::Operation, Column::Level, Column::Grant, Column::Unheld, Column::UnheldPath]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let grants = match self.used() {
            Used::Grants(grants) => grants,
            Used::Nothing => BTreeSet::new(),
        };
        let mut operation = Cell::Absent(Kind::Int);
        let mut grant = Cell::Absent(Kind::Id);
        let mut unheld = Cell::Absent(Kind::Int);
        let mut path = Cell::Absent(Kind::Bytes);
        match self.called() {
            Called::One(called) => {
                operation = Cell::Int(called.number());
                if grants.len() == 1 {
                    if let Some(only) = grants.first() {
                        grant = Cell::Id(*only);
                    }
                } else if !grants.is_empty() {
                    path = Cell::Bytes(encode_grants(&grants));
                }
            }
            Called::Many(operations) => {
                path = Cell::Bytes(encode_set(&operations, &grants));
            }
            Called::NoSingleOne => {
                if grants.len() == 1 {
                    if let Some(only) = grants.first() {
                        grant = Cell::Id(*only);
                    }
                } else if !grants.is_empty() {
                    return Err(UnitRefusal::BodyMalformed);
                }
            }
            Called::Unheld(cause) => {
                unheld = Cell::Int(cause.number());
                path = Cell::Bytes(cause.passage_bytes());
                if grants.len() == 1 {
                    if let Some(only) = grants.first() {
                        grant = Cell::Id(*only);
                    }
                } else if !grants.is_empty() {
                    return Err(UnitRefusal::BodyMalformed);
                }
            }
        }
        Ok(vec![Cell::Id(self.wall()), Cell::Id(self.node()), Cell::Id(self.transaction()), operation, Cell::Int(self.level().number()), grant, unheld, path])
    }
}

impl<C: Cause> Lends for Row<C> {}

impl<C: Cause> Reads for Row<C, Read> {
    /// The row read in its columns' one order (`columns`), each cell where the row holds it; what the act called is told from
    /// the operation, unheld and bytes columns, a refused call of a kind read back from its number and pass path by
    /// `Passed::from_stored`, and a mixed set from the bytes column's combined payload.
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let (wall, node, transaction) = (cells.id(&Column::Wall)?, cells.id(&Column::Node)?, cells.id(&Column::Transaction)?);
        let operation = cells.int_or_absent(&Column::Operation)?;
        let level = Level::from_number(cells.int(&Column::Level)?)?;
        let grant = cells.id_or_absent(&Column::Grant)?;
        let unheld = cells.int_or_absent(&Column::Unheld)?;
        let path = cells.bytes_or_absent(&Column::UnheldPath)?;
        let (called, used) = match (operation, unheld, path) {
            (Some(number), None, None) => {
                let used = match grant {
                    Some(id) => Used::Grants(BTreeSet::from([id])),
                    None => Used::Nothing,
                };
                (Called::One(Operation::from_number(number)?), used)
            }
            (Some(number), None, Some(bytes)) => {
                if grant.is_some() {
                    return Err(Refusal::UsedMalformed);
                }
                let grants = decode_grants(bytes)?;
                let used = if grants.is_empty() { Used::Nothing } else { Used::Grants(grants) };
                (Called::One(Operation::from_number(number)?), used)
            }
            (None, None, Some(bytes)) => {
                if grant.is_some() {
                    return Err(Refusal::UsedMalformed);
                }
                let MixedSet { operations, grants } = decode_set(bytes)?;
                let used = if grants.is_empty() { Used::Nothing } else { Used::Grants(grants) };
                (Called::Many(operations), used)
            }
            (None, None, None) => {
                let used = match grant {
                    Some(id) => Used::Grants(BTreeSet::from([id])),
                    None => Used::Nothing,
                };
                (Called::NoSingleOne, used)
            }
            (None, Some(number), Some(bytes)) => {
                let used = match grant {
                    Some(id) => Used::Grants(BTreeSet::from([id])),
                    None => Used::Nothing,
                };
                (Called::Unheld(C::from_stored(bytes, number)?), used)
            }
            (Some(_operation), Some(_unheld), Some(_) | None) => return Err(Refusal::CalledTwoWays),
            (None, Some(_), None) => return Err(Refusal::Unit(UnitRefusal::StoredNull)),
        };
        Ok(Self::stored(wall, node, transaction, called, level, used))
    }
}
