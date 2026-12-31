//! The webhook attempts still to come, kept in the database of the wall's environment beside its endpoints and deliveries (ADR 0014;
//! founder, 2026-12-21: "B. next", the waiting retries as append-only tagged rows, scoped to the product's own wall and database), so a
//! host that restarts makes them. One row says one thing of one act's notice to one endpoint: its next attempt waits, or its attempts
//! ended. The last row of an act and an endpoint is where the notice stands; no row is changed or removed.
//!
//! Every row carries a tag under its wall's key (design.md E4), made over the row's own insert, and a row whose tag fails is refused,
//! never delivered from: a `HeldRow` is made only by `WallWaiting::since`, once the tag is the row's own.

use crate::keys::KeyService;
use crate::refusal::Refusal;
use crate::store::{Prepared, Walled, Work};
use crate::walls::sealed_act::CameTo;
use base::id::{self, Uuid};
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Iden, PostgresQueryBuilder};
use sqlx::postgres::{PgConnection, PgPool};
use std::collections::BTreeSet;
use std::sync::Arc;
use store::kept::{self, Column, First, Kept, Second};
use store::stored::{self, Cell, Cells, Kind};
use store::tag::{TagRefusal, WallKey, row_leaf};

/// The bytes of one id in the units column.
const ID_BYTES: usize = 16;

/// The columns of the waiting table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitingColumn {
    /// The wall the act is of.
    Wall,
    /// The endpoint the notice goes to.
    Endpoint,
    /// The act's transaction.
    Transaction,
    /// The time of the notice's first attempt, seconds since the epoch.
    First,
    /// The number of the attempt that waits, absent when the attempts ended.
    Attempt,
    /// The number of the head the act is sealed in, absent when the attempts ended.
    Head,
    /// Whether the act applied, absent when the attempts ended.
    Applied,
    /// The ids of the units the act touched, one after another, absent when the attempts ended.
    Units,
    /// The row's tag under the wall's key.
    Tag,
}

impl Iden for WaitingColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => stored::shared::WALL,
            Self::Endpoint => "endpoint",
            Self::Transaction => "transaction_id",
            Self::First => "first_attempt",
            Self::Attempt => "attempt",
            Self::Head => "head_number",
            Self::Applied => "applied",
            Self::Units => "units",
            Self::Tag => "tag",
        }
    }
}

/// An attempt that waits, with what its notice is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waits {
    attempt: u8,
    head: i64,
    came: CameTo,
    units: BTreeSet<Uuid>,
}

impl Waits {
    /// The attempt `attempt` of its schedule, the first being 1, for an act in the sealed head `head` that came to `came` and touched
    /// `units`.
    #[must_use]
    pub const fn new(attempt: u8, head: i64, came: CameTo, units: BTreeSet<Uuid>) -> Self {
        Self { attempt, head, came, units }
    }

    /// The attempt's number in its schedule, the first being 1.
    #[must_use]
    pub const fn attempt(&self) -> u8 {
        self.attempt
    }

    /// The number of the sealed head the act is in.
    #[must_use]
    pub const fn head(&self) -> i64 {
        self.head
    }

    /// What came of the act.
    #[must_use]
    pub const fn came(&self) -> &CameTo {
        &self.came
    }

    /// The units the act touched.
    #[must_use]
    pub const fn units(&self) -> &BTreeSet<Uuid> {
        &self.units
    }
}

/// Where the notice of one act to one endpoint stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Its next attempt waits.
    Waits(Waits),
    /// Its attempts ended: delivered, exhausted, or dropped with its endpoint's disable.
    Ended,
}

/// One row to keep: where the notice of one act to one endpoint stands. Its wall is the store's own (`WallWaiting::wall`), never named
/// by the row's maker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingRow {
    endpoint: Uuid,
    transaction: Uuid,
    first: i64,
    step: Step,
}

impl WaitingRow {
    /// The notice of the act `transaction` to `endpoint`, whose first attempt was at `first`, seconds since the epoch, stands at `step`.
    #[must_use]
    pub const fn new(endpoint: Uuid, transaction: Uuid, first: i64, step: Step) -> Self {
        Self { endpoint, transaction, first, step }
    }

    /// The endpoint the notice goes to.
    #[must_use]
    pub const fn endpoint(&self) -> Uuid {
        self.endpoint
    }

    /// The act's transaction.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The time of the notice's first attempt, seconds since the epoch.
    #[must_use]
    pub const fn first(&self) -> i64 {
        self.first
    }

    /// Where it stands.
    #[must_use]
    pub const fn step(&self) -> &Step {
        &self.step
    }
}

/// A row read back whose tag is its own under its wall's key, with that wall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldRow {
    wall: Uuid,
    row: WaitingRow,
}

impl HeldRow {
    /// The wall whose key holds the row's tag.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The row.
    #[must_use]
    pub const fn row(&self) -> &WaitingRow {
        &self.row
    }
}

/// A row as the table holds it, its tag not checked: its wall and its tag beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaggedRow {
    wall: Uuid,
    row: WaitingRow,
    tag: [u8; 32],
}

impl TaggedRow {
    /// `row` of `key`'s wall, tagged under it.
    fn under(key: &WallKey, row: WaitingRow) -> Result<Self, Refusal> {
        let mut tagged = Self { wall: key.wall(), row, tag: [0; 32] };
        tagged.tag = key.tag(&tagged.leaf()?)?;
        Ok(tagged)
    }

    /// The row once its tag is its own under `key`.
    fn held(self, key: &WallKey) -> Result<HeldRow, Refusal> {
        match key.holds(&self.leaf()?, &self.tag) {
            Ok(()) => Ok(HeldRow { wall: self.wall, row: self.row }),
            Err(TagRefusal::Mismatch) => Err(Refusal::RowTagFailed),
            Err(TagRefusal::KeyUnusable) => Err(TagRefusal::KeyUnusable.into()),
        }
    }

    /// The leaf the tag is made over: the row's insert and its every value but the tag's own slot (`store::tag::row_leaf`).
    fn leaf(&self) -> Result<[u8; 32], Refusal> {
        let (sql, values) = kept::insert(self)?.build(PostgresQueryBuilder);
        let (_tag, stated) = values.0.split_last().ok_or(UnitRefusal::StatementMismatch)?;
        Ok(row_leaf(&sql, stated)?)
    }
}

impl Kept for TaggedRow {
    type Column = WaitingColumn;
    type Refusal = Refusal;
    type Lookups = ([WaitingColumn; 2], [WaitingColumn; 2]);
    const TABLE: store::table::Kept = store::table::Kept::WebhookWaiting;

    /// A wall's rows since a time (`WallWaiting::since`), and the walls with a row since a time (`WebhookWaiting::walls`).
    fn lookups() -> Self::Lookups {
        ([WaitingColumn::Wall, WaitingColumn::First], [WaitingColumn::First, WaitingColumn::Wall])
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(WaitingColumn::Wall, Kind::Id),
            Column::always(WaitingColumn::Endpoint, Kind::Id),
            Column::always(WaitingColumn::Transaction, Kind::Id),
            Column::always(WaitingColumn::First, Kind::Int),
            Column::may_be_absent(WaitingColumn::Attempt, Kind::Int),
            Column::may_be_absent(WaitingColumn::Head, Kind::Int),
            Column::may_be_absent(WaitingColumn::Applied, Kind::Flag),
            Column::may_be_absent(WaitingColumn::Units, Kind::Bytes),
            Column::always(WaitingColumn::Tag, Kind::Leaf),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let mut cells = vec![Cell::Id(self.wall), Cell::Id(self.row.endpoint), Cell::Id(self.row.transaction), Cell::Int(self.row.first)];
        match &self.row.step {
            Step::Waits(waits) => cells.extend([
                Cell::Int(i64::from(waits.attempt)),
                Cell::Int(waits.head),
                Cell::Flag(match waits.came {
                    CameTo::Applied => true,
                    CameTo::Refused => false,
                }),
                Cell::Bytes(waits.units.iter().flat_map(|unit| unit.as_bytes().iter().copied()).collect()),
            ]),
            Step::Ended => cells.extend([Cell::Absent(Kind::Int), Cell::Absent(Kind::Int), Cell::Absent(Kind::Flag), Cell::Absent(Kind::Bytes)]),
        }
        cells.push(Cell::Leaf(self.tag));
        Ok(cells)
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&WaitingColumn::Wall)?;
        let endpoint = cells.id(&WaitingColumn::Endpoint)?;
        let transaction = cells.id(&WaitingColumn::Transaction)?;
        let first = cells.int(&WaitingColumn::First)?;
        let attempt = cells.int_or_absent(&WaitingColumn::Attempt)?;
        let head = cells.int_or_absent(&WaitingColumn::Head)?;
        let applied = cells.flag_or_absent(&WaitingColumn::Applied)?;
        let units = cells.bytes_or_absent(&WaitingColumn::Units)?;
        let step = match (attempt, head, applied, units) {
            (Some(attempt), Some(head), Some(applied), Some(units)) => Step::Waits(Waits {
                attempt: u8::try_from(attempt).map_err(|_outside| UnitRefusal::StoredKindMismatch)?,
                head,
                came: if applied { CameTo::Applied } else { CameTo::Refused },
                units: units_of(units)?,
            }),
            (None, None, None, None) => Step::Ended,
            (Some(_) | None, Some(_) | None, Some(_) | None, Some(_) | None) => return Err(UnitRefusal::StoredKindMismatch.into()),
        };
        let tag = cells.leaf(&WaitingColumn::Tag)?;
        Ok(Self { wall, row: WaitingRow { endpoint, transaction, first, step }, tag })
    }
}

/// The ids `bytes` hold, one after another.
fn units_of(bytes: &[u8]) -> Result<BTreeSet<Uuid>, Refusal> {
    let (ids, rest) = bytes.as_chunks::<ID_BYTES>();
    if !rest.is_empty() {
        return Err(UnitRefusal::StoredIdNotSixteenBytes.into());
    }
    let mut units = BTreeSet::new();
    for unit in ids {
        let _first = units.insert(id::from_bytes(*unit)?);
    }
    Ok(units)
}

/// The waiting table of one environment's database, made, and the key service its walls' keys are read from.
#[derive(Debug, Clone)]
pub struct WebhookWaiting {
    pool: PgPool,
    keys: Arc<dyn KeyService>,
}

impl WebhookWaiting {
    /// The table in the database `pool` reaches, made when absent: once, where the database is made ready, as every kept table; its
    /// walls' keys are those `keys` holds.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn made(pool: PgPool, keys: Arc<dyn KeyService>) -> Result<Self, Refusal> {
        let _table = crate::kept::made::<TaggedRow>(&pool).await?;
        Ok(Self { pool, keys })
    }

    /// The rows of `wall` alone, under its key.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall.
    pub async fn of_wall(&self, wall: Uuid) -> Result<WallWaiting, Refusal> {
        Ok(WallWaiting { pool: self.pool.clone(), key: self.keys.wall_key(wall).await? })
    }

    /// The walls with a row whose first attempt is at or after `first`, seconds since the epoch: those a restarted host reads. A wall is
    /// only named here; its rows are read, and their tags checked, by `WallWaiting::since`.
    ///
    /// # Errors
    /// The database library's refusal, typed; the refusal of a wall that is no id.
    pub async fn walls(&self, first: i64) -> Result<BTreeSet<Uuid>, Refusal> {
        let select = kept::named_from::<TaggedRow, Second>(Second::Index,Cell::Int(first));
        let mut walls = BTreeSet::new();
        for row in Prepared::select(&select)?.bound().fetch_all(&self.pool).await? {
            let cells = Work::cells_of(&row)?;
            let _first = walls.insert(stored::Row::of(vec![WaitingColumn::Wall], &cells).id(&WaitingColumn::Wall)?);
        }
        Ok(walls)
    }
}

/// The waiting rows of one wall: it appends and reads that wall's rows and no other's, each tagged and checked under the wall's key.
#[derive(Debug)]
pub struct WallWaiting {
    pool: PgPool,
    key: WallKey,
}

impl WallWaiting {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.key.wall()
    }

    /// `rows` appended, all of them or none.
    ///
    /// # Errors
    /// The refusal of a value or of the tag; the database library's refusal, typed.
    pub async fn keep(&self, rows: Vec<WaitingRow>) -> Result<(), Refusal> {
        let mut transaction = Walled::append(&self.pool, self.wall()).await?;
        self.sent(rows, transaction.connection()).await?;
        transaction.commit().await
    }

    /// `record` appended to its own kept table of this database, made before, and `rows` to this one, all of them or none: an attempt's
    /// delivery record never stands without where its notice stands after it.
    ///
    /// # Errors
    /// The refusal of a value or of the tag; the database library's refusal, typed.
    pub async fn keep_beside<K: Kept>(&self, record: &K, rows: Vec<WaitingRow>) -> Result<(), Refusal> {
        let mut transaction = Walled::append(&self.pool, self.wall()).await?;
        Prepared::insert(&kept::insert(record)?)?.one_written(transaction.connection()).await?;
        self.sent(rows, transaction.connection()).await?;
        transaction.commit().await
    }

    /// Each of `rows` tagged and inserted on `connection`; `RowNotFound` for one the database answers it did not write.
    async fn sent(&self, rows: Vec<WaitingRow>, connection: &mut PgConnection) -> Result<(), Refusal> {
        for row in rows {
            Prepared::insert(&kept::insert(&TaggedRow::under(&self.key, row)?)?)?.one_written(&mut *connection).await?;
        }
        Ok(())
    }

    /// The wall's rows whose first attempt is at or after `first`, seconds since the epoch, in the order appended, each once its tag is
    /// its own.
    ///
    /// # Errors
    /// `RowTagFailed` for a row whose tag is not its own under the wall's key; the database library's refusal, typed; the refusal of a
    /// row that cannot be read.
    pub async fn since(&self, first: i64) -> Result<Vec<HeldRow>, Refusal> {
        let select = kept::select_from::<TaggedRow, First>(First::Index,Cell::Id(self.key.wall()), Cell::Int(first));
        let mut rows = Vec::new();
        for row in Prepared::select(&select)?.bound().fetch_all(&self.pool).await? {
            let cells = Work::cells_of(&row)?;
            rows.push(TaggedRow::read(&stored::Row::of(kept::names::<TaggedRow>(), &cells))?.held(&self.key)?);
        }
        Ok(rows)
    }
}
