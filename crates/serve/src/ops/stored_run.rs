//! One readiness run as the sandbox database keeps it (founder, 2026-12-17: "we should not use file."): one row of the kept table
//! `readiness_runs`, appended once its checks are measured and never changed. The table is in the sandbox environment's database,
//! the one a readiness run measures (design.md section 8: "A readiness run measures a product's latest kinds in its sandbox").

use super::readiness_bodies::CheckAnswer;
use base::id::Uuid;
use base::refusal::Refusal as BaseRefusal;
use engine::refusal::Refusal;
use sea_query::Iden;
use store::kept::{Column, Kept};
use store::stored::{Cell, Cells, Kind};

/// The columns of the readiness runs table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunColumn {
    /// The sandbox wall the run measured.
    Wall,
    /// The run's id.
    Id,
    /// The kind version measured.
    Version,
    /// When the run opened, microseconds since the epoch.
    OpenedAt,
    /// When the run closed, microseconds since the epoch.
    ClosedAt,
    /// The run's checks, in order, as their JSON text.
    Checks,
}

impl Iden for RunColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => store::stored::shared::WALL,
            Self::Id => "id",
            Self::Version => "version",
            Self::OpenedAt => "opened_at",
            Self::ClosedAt => "closed_at",
            Self::Checks => "checks",
        }
    }
}

/// One readiness run, measured and closed: a run is kept only once its checks are measured, so it always states when it closed.
#[derive(Debug)]
pub struct StoredRun {
    pub(super) wall: Uuid,
    pub(super) id: Uuid,
    pub(super) version: i64,
    pub(super) opened_at: i64,
    pub(super) closed_at: i64,
    pub(super) checks: Vec<CheckAnswer>,
}

impl Kept for StoredRun {
    type Column = RunColumn;
    type Refusal = Refusal;
    type Lookups = ([RunColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::ReadinessRuns;

    fn lookups() -> Self::Lookups {
        ([RunColumn::Wall],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(RunColumn::Wall, Kind::Id),
            Column::always(RunColumn::Id, Kind::Id),
            Column::always(RunColumn::Version, Kind::Int),
            Column::always(RunColumn::OpenedAt, Kind::Time),
            Column::always(RunColumn::ClosedAt, Kind::Time),
            Column::always(RunColumn::Checks, Kind::Text),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, BaseRefusal> {
        let checks = serde_json::to_string(&self.checks).map_err(|_unwritten| BaseRefusal::StoredKindMismatch)?;
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.id), Cell::Int(self.version), Cell::Time(self.opened_at), Cell::Time(self.closed_at), Cell::Text(checks)])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&RunColumn::Wall)?;
        let id = cells.id(&RunColumn::Id)?;
        let version = cells.int(&RunColumn::Version)?;
        let opened_at = cells.time(&RunColumn::OpenedAt)?;
        let closed_at = cells.time(&RunColumn::ClosedAt)?;
        let checks = serde_json::from_str(cells.text(&RunColumn::Checks)?).map_err(|_unread| Refusal::Unit(BaseRefusal::StoredKindMismatch))?;
        Ok(Self { wall, id, version, opened_at, closed_at, checks })
    }
}
