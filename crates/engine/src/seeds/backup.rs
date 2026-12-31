//! What each product's backups came to, kept in the secrets database (ADR 0013; docs/defects.md rows 134 and 144): one row appended for
//! each snapshot taken or failed, each time the transaction log's archive began or failed, and each restore or drill. The rows are only
//! appended; a product's history, its restore points and the last success and failure of its databases are read from them, never kept
//! a second time.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Iden;
use sqlx::postgres::PgPool;
use store::kept::{Column, First, Kept};
use store::stored::{Cell, Cells, Kind};

/// The columns of the product backups table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupColumn {
    /// The product whose backups the row is of.
    Product,
    /// When it came to this, in microseconds since 1970.
    At,
    /// The event's word.
    Event,
    /// The log's line the event is of, absent for an event of none.
    Lineage,
    /// The snapshot the event is of, absent for an event of none.
    Snapshot,
    /// When the work began, absent for an event that is no work.
    Began,
    /// The point restored to, absent for the latest and for an event that is no restore.
    Point,
    /// How many units a restore's check held out, absent for an event that is no restore.
    Held,
    /// Why it failed, absent for an event that did not.
    Cause,
}

impl Iden for BackupColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::At => "at",
            Self::Event => "event",
            Self::Lineage => "lineage",
            Self::Snapshot => "snapshot",
            Self::Began => "began",
            Self::Point => "point",
            Self::Held => "held",
            Self::Cause => "cause",
        }
    }
}

/// The point a restore goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestorePoint {
    /// The end of the archived log: every commit that was acknowledged.
    Latest,
    /// A time, in microseconds since 1970: every commit up to it.
    At(i64),
}

/// What a restore is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestorePurpose {
    /// The product's own server is replaced by the restored one.
    Recovery,
    /// The monthly drill: the restored server is checked, timed and removed, and the product's own is not touched.
    Drill,
}

/// What a product's backups came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupEvent {
    /// The archive of the transaction log began, on the line `lineage`.
    LogBegan {
        /// The log's line: one from the server's making, or from the restore that made it, to the next restore.
        lineage: Uuid,
    },
    /// The archive of the transaction log failed: from here to the next `LogBegan` no commit is acknowledged.
    LogFailed {
        /// The log's line.
        lineage: Uuid,
        /// Why.
        cause: String,
    },
    /// A base snapshot of the product's three databases stands whole in the bucket.
    SnapshotTaken {
        /// The log's line the snapshot is replayed with.
        lineage: Uuid,
        /// The snapshot.
        snapshot: Uuid,
        /// When it began.
        began: i64,
    },
    /// A base snapshot failed: none of the three databases has one from it.
    SnapshotFailed {
        /// Why.
        cause: String,
    },
    /// A recovery restored the product and its check ran.
    Recovered {
        /// The snapshot it was restored from.
        snapshot: Uuid,
        /// When it began.
        began: i64,
        /// The point it was restored to.
        point: RestorePoint,
        /// How many units the check held out.
        held: i64,
    },
    /// A recovery failed.
    RecoveryFailed {
        /// The point asked for.
        point: RestorePoint,
        /// Why.
        cause: String,
    },
    /// A drill restored a copy of the product and its check ran.
    Drilled {
        /// The snapshot it was restored from.
        snapshot: Uuid,
        /// When it began.
        began: i64,
        /// The point it was restored to.
        point: RestorePoint,
        /// How many units the check held out.
        held: i64,
    },
    /// A drill failed.
    DrillFailed {
        /// The point asked for.
        point: RestorePoint,
        /// Why.
        cause: String,
    },
}

/// One appended event of a product's backups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRow {
    product: Uuid,
    at: i64,
    event: BackupEvent,
}

impl BackupRow {
    /// `event` of `product`'s backups at `at`, in microseconds since 1970.
    #[must_use]
    pub const fn new(product: Uuid, at: i64, event: BackupEvent) -> Self {
        Self { product, at, event }
    }

    /// The product.
    #[must_use]
    pub const fn product(&self) -> Uuid {
        self.product
    }

    /// When, in microseconds since 1970.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }

    /// What it came to.
    #[must_use]
    pub const fn event(&self) -> &BackupEvent {
        &self.event
    }
}

/// The stored cell of a restore's point.
fn point_cell(point: &RestorePoint) -> Cell {
    match point {
        RestorePoint::Latest => Cell::Absent(Kind::Time),
        RestorePoint::At(micros) => Cell::Time(*micros),
    }
}

/// The restore's point read back: the column states the latest by its absence.
/// The cells after the event's word, in the order lineage, snapshot, began, point, held, cause.
fn detail(event: &BackupEvent) -> [Cell; 6] {
    let (no_id, no_time, no_int, no_text) = (Cell::Absent(Kind::Id), Cell::Absent(Kind::Time), Cell::Absent(Kind::Int), Cell::Absent(Kind::Text));
    match event {
        BackupEvent::LogBegan { lineage } => [Cell::Id(*lineage), no_id, no_time.clone(), no_time, no_int, no_text],
        BackupEvent::LogFailed { lineage, cause } => [Cell::Id(*lineage), no_id, no_time.clone(), no_time, no_int, Cell::Text(cause.clone())],
        BackupEvent::SnapshotTaken { lineage, snapshot, began } => [Cell::Id(*lineage), Cell::Id(*snapshot), Cell::Time(*began), no_time, no_int, no_text],
        BackupEvent::SnapshotFailed { cause } => [no_id.clone(), no_id, no_time.clone(), no_time, no_int, Cell::Text(cause.clone())],
        BackupEvent::Recovered { snapshot, began, point, held } | BackupEvent::Drilled { snapshot, began, point, held } => {
            [no_id, Cell::Id(*snapshot), Cell::Time(*began), point_cell(point), Cell::Int(*held), no_text]
        }
        BackupEvent::RecoveryFailed { point, cause } | BackupEvent::DrillFailed { point, cause } => {
            [no_id.clone(), no_id, no_time, point_cell(point), no_int, Cell::Text(cause.clone())]
        }
    }
}

impl BackupEvent {
    /// The event's word, as its row states it.
    const fn word(&self) -> &'static str {
        match self {
            Self::LogBegan { .. } => "log began",
            Self::LogFailed { .. } => "log failed",
            Self::SnapshotTaken { .. } => "snapshot taken",
            Self::SnapshotFailed { .. } => "snapshot failed",
            Self::Recovered { .. } => "recovered",
            Self::RecoveryFailed { .. } => "recovery failed",
            Self::Drilled { .. } => "drilled",
            Self::DrillFailed { .. } => "drill failed",
        }
    }

    /// The event read back from its word and its cells, every column consumed in row order.
    fn read(cells: &dyn Cells<BackupColumn>) -> Result<Self, UnitRefusal> {
        let word = cells.text(&BackupColumn::Event)?.to_owned();
        let lineage = cells.id_or_absent(&BackupColumn::Lineage)?;
        let snapshot = cells.id_or_absent(&BackupColumn::Snapshot)?;
        let began = cells.time_or_absent(&BackupColumn::Began)?;
        let point = match cells.time_or_absent(&BackupColumn::Point)? {
            None => RestorePoint::Latest,
            Some(micros) => RestorePoint::At(micros),
        };
        let held = cells.int_or_absent(&BackupColumn::Held)?;
        let cause = cells.text_or_absent(&BackupColumn::Cause)?.map(str::to_owned);
        if word == "log began" {
            Ok(Self::LogBegan { lineage: lineage.ok_or(UnitRefusal::StoredNull)? })
        } else if word == "log failed" {
            Ok(Self::LogFailed { lineage: lineage.ok_or(UnitRefusal::StoredNull)?, cause: cause.ok_or(UnitRefusal::StoredNull)? })
        } else if word == "snapshot taken" {
            Ok(Self::SnapshotTaken {
                lineage: lineage.ok_or(UnitRefusal::StoredNull)?,
                snapshot: snapshot.ok_or(UnitRefusal::StoredNull)?,
                began: began.ok_or(UnitRefusal::StoredNull)?,
            })
        } else if word == "snapshot failed" {
            Ok(Self::SnapshotFailed { cause: cause.ok_or(UnitRefusal::StoredNull)? })
        } else if word == "recovered" {
            Ok(Self::Recovered {
                snapshot: snapshot.ok_or(UnitRefusal::StoredNull)?,
                began: began.ok_or(UnitRefusal::StoredNull)?,
                point,
                held: held.ok_or(UnitRefusal::StoredNull)?,
            })
        } else if word == "recovery failed" {
            Ok(Self::RecoveryFailed { point, cause: cause.ok_or(UnitRefusal::StoredNull)? })
        } else if word == "drilled" {
            Ok(Self::Drilled {
                snapshot: snapshot.ok_or(UnitRefusal::StoredNull)?,
                began: began.ok_or(UnitRefusal::StoredNull)?,
                point,
                held: held.ok_or(UnitRefusal::StoredNull)?,
            })
        } else if word == "drill failed" {
            Ok(Self::DrillFailed { point, cause: cause.ok_or(UnitRefusal::StoredNull)? })
        } else {
            Err(UnitRefusal::StoredKindMismatch)
        }
    }
}

impl Kept for BackupRow {
    type Column = BackupColumn;
    type Refusal = Refusal;
    type Lookups = ([BackupColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::ProductBackups;

    fn lookups() -> Self::Lookups {
        ([BackupColumn::Product],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(BackupColumn::Product, Kind::Id),
            Column::always(BackupColumn::At, Kind::Time),
            Column::always(BackupColumn::Event, Kind::Text),
            Column::may_be_absent(BackupColumn::Lineage, Kind::Id),
            Column::may_be_absent(BackupColumn::Snapshot, Kind::Id),
            Column::may_be_absent(BackupColumn::Began, Kind::Time),
            Column::may_be_absent(BackupColumn::Point, Kind::Time),
            Column::may_be_absent(BackupColumn::Held, Kind::Int),
            Column::may_be_absent(BackupColumn::Cause, Kind::Text),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let mut cells = vec![Cell::Id(self.product), Cell::Time(self.at), Cell::Text(self.event.word().to_owned())];
        cells.extend(detail(&self.event));
        Ok(cells)
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let product = cells.id(&BackupColumn::Product)?;
        let at = cells.time(&BackupColumn::At)?;
        Ok(Self { product, at, event: BackupEvent::read(cells)? })
    }
}

/// The product backups table in the secrets database `secrets`, made when absent.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn table(secrets: &PgPool) -> Result<crate::kept::Table<BackupRow>, Refusal> {
    crate::kept::made::<BackupRow>(secrets).await
}

/// The events of `product`'s backups, in the order they were appended.
///
/// # Errors
/// The database library's refusal, typed; the refusal of a stored row that is no event.
pub async fn of(table: &crate::kept::Table<BackupRow>, product: Uuid) -> Result<Vec<BackupRow>, Refusal> {
    table.read(First::Index, [Cell::Id(product)]).await
}
