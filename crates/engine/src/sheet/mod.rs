//! The sheet of a batch (design.md section 8): every row a batch writes, tagged and its leaf made when it is put, held until the batch
//! sends them in one go. It stands above the store, whose statements it joins, and above the seal's statement of what each table's rows
//! are to it (`sealing::Sealing`).

use crate::bind::Param;
use crate::keys::{KeyService, WrapKey};
use crate::refusal::Refusal;
use crate::sealing::{Reached, Sealing};
use crate::store::{Prepared, Walled};
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Alias, CommonTableExpression, DynIden, Expr, InsertStatement, IntoIden, PostgresQueryBuilder, Query, WithClause};
use seal::row::Row as _;
use seal::table::Table as SealTable;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;
use ::store::tag::{self, WallKey};
use store::stored::{Cell, Cover, Keep, Lends, RowColumn, Sink};

pub mod marks;

/// What the rows of one table have in common, held once for the table and not read out of any statement's text: its name, its
/// columns and the tag's, the text of its inserts up to their values, and what the seal does with its rows. The text is the one
/// the unit's own insert of a row of the table builds (`Lends::insert`); it is made from the typed names and checked against that
/// insert of the first row the table is written with, so a change of the builder is a refusal here and never a mismatched tag.
#[derive(Debug)]
pub struct Shape {
    table: DynIden,
    /// The table's columns in the order of a row's values, its tag's last: what every insert of its rows names (`Sheet::joined`).
    columns: Vec<DynIden>,
    /// The place of each column among the row's values, by the column's name: the form the schema's references name their columns in
    /// (`Reference::columns`), read only by `Sheet::marks`; the seal finds its key column by the row's own column enum (`Sealing::of`).
    places: HashMap<String, usize>,
    /// The insert of one row as its tag is made over it: the unit's own insert, as sea-query builds it.
    single: String,
    sealing: Sealing,
}

impl Shape {
    /// The shape of the table `row` is of.
    ///
    /// # Errors
    /// `StatementMismatch` when the unit's own insert carries another number of values than the table's columns and its tag.
    fn of<S: Lends>(row: &S) -> Result<Self, Refusal> {
        let table = Prepared::table_of::<S>()?;
        let mut columns: Vec<DynIden> = S::columns().into_iter().map(IntoIden::into_iden).collect();
        columns.push(RowColumn::Tag.into_iden());
        let insert = row.insert()?;
        let single = insert.sql().to_owned();
        if insert.values().len() != columns.len() {
            return Err(UnitRefusal::StatementMismatch.into());
        }
        let places = columns.iter().enumerate().map(|(place, column)| (column.to_string(), place)).collect();
        let sealing = Sealing::of::<S>()?;
        Ok(Self { table, columns, places, single, sealing })
    }

    /// How many values one row carries, its tag's slot included.
    const fn width(&self) -> usize {
        self.columns.len()
    }
}

/// The rows of one table a sheet holds: their values in order, a row after a row, each with its tag in its slot.
#[derive(Debug)]
pub struct Rows {
    shape: Arc<Shape>,
    params: Vec<Param>,
}

impl Rows {
    /// How many rows are held.
    ///
    /// # Errors
    /// `StatementMismatch` for a shape of no column, which no table has.
    fn count(&self) -> Result<usize, Refusal> {
        Ok(self.params.len().checked_div(self.shape.width()).ok_or(UnitRefusal::StatementMismatch)?)
    }
}

/// One statement of the rows of a batch: the inserts of one table joined into one, and the inserts of every table joined into one
/// `WITH`, so a batch is one round trip, not one for each row.
#[derive(Debug)]
pub struct Joined {
    sql: String,
    params: Vec<Param>,
}

impl Joined {
    /// Run the statement in `transaction`, held to the batch's wall: a statement alone runs in one too, since the wall's setting lasts
    /// only within a transaction. The rows written are not counted: a `WITH` of inserts answers the count of the `SELECT` it ends in.
    ///
    /// # Errors
    /// The database library's refusal, typed: a key, a reference or a check the table holds.
    pub(crate) async fn run(self, transaction: &mut Walled<'_>) -> Result<(), Refusal> {
        let _done = Prepared::binding(&self.sql, self.params.into_iter()).execute(transaction.connection()).await?;
        Ok(())
    }
}

/// The shape a row names: the table it is in and how many columns it states. A table holds more than one row shape (the
/// unit versions table holds a version, a fact and a holding row; the transactions table a header and a path row), so the table
/// alone is not one shape; the row's own column count tells them apart.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SheetKey {
    /// A sealed table, named by the row type's own reach, with its row's column count.
    Table(store::table::Table, usize),
    /// A table outside the sealed record, named by the row type's own table statement, with its row's column count.
    Named(String, usize),
}

/// What a batch writes, kept to be sent in one go: every row put is tagged under the wall's key and its leaf for the seal made when
/// it is put, the database is told of none of them until `Sheet::send`, and a sheet that is dropped has written nothing. It holds
/// the database's time the batch was read at, so every act of the batch takes the one time.
#[derive(Debug)]
pub struct Sheet {
    key: WallKey,
    wrap: WrapKey,
    reading: i64,
    /// The rows, a table at a time, in the order the tables were first written.
    tables: Vec<Rows>,
    /// The place of a table among `tables`, by the table each row itself names: its shape is made once a sheet, when its first row is put.
    index: HashMap<SheetKey, usize>,
    /// The cells of the rows the seal reads back (`Hung::kept`), by their sealed table and the key each carries, every key a kept
    /// row defines seeded when the row is put (`Sheet::seed`).
    kept: HashMap<(SealTable, Uuid), Vec<Vec<Cell>>>,
    /// The leaves of the rows the seal covers, by table and the key each row carries (`Sheet::leaves`), seeded as `kept` is.
    leaves: HashMap<(SealTable, Uuid), Vec<[u8; 32]>>,
}

impl Sheet {
    /// A sheet of `wall`'s batch, whose acts take `reading` for their time, under the key the key service holds for the wall.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall.
    pub(crate) async fn begin(wall: Uuid, keys: &Arc<dyn KeyService>, reading: i64) -> Result<Self, Refusal> {
        let key = keys.wall_key(wall).await?;
        let wrap = keys.wrap_key(wall).await?;
        Ok(Self { key, wrap, reading, tables: Vec::new(), index: HashMap::new(), kept: HashMap::new(), leaves: HashMap::new() })
    }

    /// The wall the sheet's batch is of: its key's.
    #[must_use]
    pub(crate) const fn wall(&self) -> Uuid {
        self.key.wall()
    }

    /// The wall's wrapping key for personal values, fetched with the rest of the sheet's keys.
    #[must_use]
    pub(crate) const fn wrap(&self) -> &WrapKey {
        &self.wrap
    }

    /// The database's time, or the replayed time, the batch was read at.
    #[must_use]
    pub(crate) const fn reading(&self) -> i64 {
        self.reading
    }

    /// The cells of the rows of the sealed table `table` the seal reads back that carry `key`: an empty group for a key a kept row
    /// defined (`Sheet::seed`) with no row of the table under it. A table whose cells are not kept is refused by the reader
    /// (`Sheet::wrote`), never read as empty.
    ///
    /// # Errors
    /// `GroupKeyUnexpected` for a key no row put defined and no row of the table carries.
    pub(crate) fn kept(&self, table: SealTable, key: Uuid) -> Result<&[Vec<Cell>], Refusal> {
        self.kept.get(&(table, key)).map(Vec::as_slice).ok_or(Refusal::GroupKeyUnexpected)
    }

    /// The leaves of the rows of `table` that carry `key`, as they were put: an empty group for a key a kept row defined
    /// (`Sheet::seed`) with no row of the table under it. A table the writer makes no leaf of is refused by the reader
    /// (`Sheet::cover`), never read as empty.
    ///
    /// # Errors
    /// `GroupKeyUnexpected` for a key no row put defined and no row of the table carries.
    pub(crate) fn leaves(&self, table: SealTable, key: Uuid) -> Result<&[[u8; 32]], Refusal> {
        self.leaves.get(&(table, key)).map(Vec::as_slice).ok_or(Refusal::GroupKeyUnexpected)
    }

    /// Seed the groups the seal asks for under `key`, what `reached` says it is a key of: every kept table and every covered table
    /// that hangs on it (`Reached::kept`, `Reached::covered`), so a table with no row under the key is an empty group.
    fn seed(&mut self, reached: &Reached, key: Uuid) {
        for table in reached.kept() {
            match self.kept.entry((table, key)) {
                Entry::Occupied(_held) => {}
                Entry::Vacant(group) => {
                    let _seeded = group.insert(Vec::new());
                }
            }
        }
        for table in reached.covered() {
            match self.leaves.entry((table, key)) {
                Entry::Occupied(_held) => {}
                Entry::Vacant(group) => {
                    let _seeded = group.insert(Vec::new());
                }
            }
        }
    }

    /// The statements that send what is put: the rows of each table are one insert, in the order the tables were first written, and
    /// the inserts are one `WITH` statement, so the database checks them together at the statement's end. More than
    /// `Prepared::PARAMETERS` values go in more statements, in order.
    pub(crate) fn joined(&self) -> Result<Vec<Joined>, Refusal> {
        // One value of a statement of more than one insert is the `SELECT` its `WITH` ends in (`Sheet::with`).
        let budget = Prepared::PARAMETERS.checked_sub(1).ok_or(Refusal::StatementTooWide)?;
        let mut statements: Vec<Joined> = Vec::new();
        let mut arms: Vec<InsertStatement> = Vec::new();
        let mut carried = 0_usize;
        for table in &self.tables {
            let (width, count) = (table.shape.width(), table.count()?);
            let mut sent = 0_usize;
            while sent < count {
                let room = budget.checked_sub(carried).ok_or(UnitRefusal::StatementMismatch)?.checked_div(width).ok_or(UnitRefusal::StatementMismatch)?;
                if room == 0 {
                    statements.push(Self::with(std::mem::take(&mut arms))?);
                    carried = 0;
                    continue;
                }
                // The rows this statement takes: all that are left of the table when they fit, else as many as fill the room.
                let left = count.checked_sub(sent).ok_or(UnitRefusal::StatementMismatch)?;
                let rows = match left.cmp(&room) {
                    std::cmp::Ordering::Less | std::cmp::Ordering::Equal => left,
                    std::cmp::Ordering::Greater => room,
                };
                let first = sent.checked_mul(width).ok_or(Refusal::StatementTooWide)?;
                let last = rows.checked_mul(width).and_then(|values| first.checked_add(values)).ok_or(Refusal::StatementTooWide)?;
                let mut insert = Query::insert();
                let _into = insert.into_table(table.shape.table.clone()).columns(table.shape.columns.clone());
                for row in table.params.get(first..last).ok_or(UnitRefusal::StatementMismatch)?.chunks(width) {
                    let _row = insert.values(row.iter().map(|param| Expr::val(param.value()))).map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
                }
                arms.push(insert);
                carried = rows.checked_mul(width).and_then(|values| carried.checked_add(values)).ok_or(Refusal::StatementTooWide)?;
                sent = sent.checked_add(rows).ok_or(Refusal::StatementTooWide)?;
            }
        }
        if !arms.is_empty() {
            statements.push(Self::with(arms)?);
        }
        Ok(statements)
    }

    /// The one statement of `arms`, each an insert sea-query built: the insert itself for one, and for more a `WITH` of them ending in
    /// a `SELECT`, so the database checks them together at the statement's end. No text of it is written by hand (ban 13).
    ///
    /// # Errors
    /// `ValueNotBound` or `ValueOutOfRange` for a value the contract does not bind.
    fn with(arms: Vec<InsertStatement>) -> Result<Joined, Refusal> {
        let (sql, values) = match <[InsertStatement; 1]>::try_from(arms) {
            Ok([only]) => only.build(PostgresQueryBuilder),
            Err(many) => {
                let mut clause = WithClause::new();
                for (place, insert) in many.into_iter().enumerate() {
                    let _cte = clause.cte(CommonTableExpression::new().query(insert).table_name(Alias::new(format!("a{place}"))).to_owned());
                }
                clause.query(Query::select().expr(Expr::val(1_i64)).to_owned()).build(PostgresQueryBuilder)
            }
        };
        let params = values.0.into_iter().map(Param::of).collect::<Result<Vec<Param>, Refusal>>()?;
        Ok(Joined { sql, params })
    }
}

impl Sheet {
    /// Send what is staged in `transaction`, held to the sheet's wall, and commit it: all of it is kept or none.
    ///
    /// # Errors
    /// The database library's refusal, typed: a key, a reference or a check the table holds; nothing is kept.
    pub(crate) async fn send(&self, mut transaction: Walled<'_>) -> Result<(), Refusal> {
        for statement in self.joined()? {
            statement.run(&mut transaction).await?;
        }
        transaction.commit().await
    }
}

impl Sink for Sheet {
    type Refusal = Refusal;

    /// Put one row, built by its unit: its tag made under the wall's key over the leaf of its insert, and, when the seal covers its
    /// table, its leaf for the seal, made from the cells the row states (design.md E5, section 11: the seal is over exactly what
    /// was written, so it reads none of it back).
    ///
    /// # Errors
    /// `StatementMismatch` for a row whose cells do not fill its table's columns or whose key is not an id; the unit's refusal
    /// of the row's cells; the tag's refusal.
    fn put<S: Lends>(&mut self, row: &S) -> Result<(), Refusal> {
        let cells = row.cells()?;
        // The shape the row itself names: its reach's table when the seal reaches it, else its own table statement's name,
        // and its own column count, which tells apart the row shapes one table holds.
        let width = S::columns().len();
        let key = match S::SEALING {
            store::stored::Sealing::Reached(reach) => SheetKey::Table(reach.table(), width),
            store::stored::Sealing::Outside => SheetKey::Named(Prepared::table_of::<S>()?.to_string(), width),
        };
        let at = if let Some(at) = self.index.get(&key) {
            *at
        } else {
            let shape = Arc::new(Shape::of(row)?);
            self.tables.push(Rows { shape, params: Vec::new() });
            let at = self.tables.len().checked_sub(1).ok_or(UnitRefusal::StatementMismatch)?;
            let _first = self.index.insert(key, at);
            at
        };
        let rows = self.tables.get_mut(at).ok_or(UnitRefusal::StatementMismatch)?;
        if cells.len().checked_add(1) != Some(rows.shape.width()) {
            return Err(UnitRefusal::StatementMismatch.into());
        }
        let tag = self.key.tag(&tag::row_leaf(&rows.shape.single, &cells.iter().cloned().map(Cell::value).collect::<Vec<_>>())?)?;
        // The keys this row defines for the commit's reach: only a kept row defines any (`Hung::defined`).
        let mut defined = Vec::new();
        match &rows.shape.sealing {
            Sealing::Nothing => {}
            Sealing::Reached(hung) => {
                let Some(Cell::Id(key)) = cells.get(hung.key_at()) else {
                    return Err(UnitRefusal::StatementMismatch.into());
                };
                let at = (hung.table(), *key);
                match hung.cover() {
                    Cover::Leaf => {
                        // The group is made first, so a row whose leaf is refused leaves the same empty group a seeded key has.
                        let group = match self.leaves.entry(at.clone()) {
                            Entry::Occupied(held) => held.into_mut(),
                            Entry::Vacant(first) => first.insert(Vec::new()),
                        };
                        group.push(row.leaf_in::<Refusal>(hung.table())?);
                    }
                    Cover::Nothing => {}
                }
                match hung.kept() {
                    Keep::Cells => {
                        let read: Vec<Cell> = cells.iter().cloned().map(Param::from).map(|sent| Cell::from(&sent)).collect();
                        defined = hung.defined(&read)?;
                        match self.kept.entry(at) {
                            Entry::Occupied(held) => held.into_mut().push(read),
                            Entry::Vacant(first) => first.insert(Vec::new()).push(read),
                        }
                    }
                    Keep::Nothing => {}
                }
            }
        }
        rows.params.extend(cells.into_iter().map(Param::from));
        rows.params.push(Param::Bytes(tag.to_vec()));
        for (reached, key) in defined {
            self.seed(&reached, key);
        }
        Ok(())
    }
}
