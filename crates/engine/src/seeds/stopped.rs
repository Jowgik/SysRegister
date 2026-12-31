//! Each product's stop state kept in the secrets database, so a restarted host keeps a stopped product stopped.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Iden;
use store::kept::{Column, Kept};
use store::stored::{Cell, Cells, Kind};
use sqlx::postgres::PgPool;

/// The columns of the product stop states table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopColumn {
    /// The product whose state is kept.
    Product,
    /// Whether the product stands stopped by an order.
    Stopped,
}

impl Iden for StopColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::Stopped => "stopped",
        }
    }
}

/// What the latest stop or restore order of a product left it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ordered {
    /// Stopped: nothing wakes it until it is restored.
    Stopped,
    /// Restored: it wakes on a request, as a product never stopped does.
    Restored,
}

/// One appended stop state of a product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopRow {
    product: Uuid,
    left: Ordered,
}

impl StopRow {
    /// What an order `left` of `product`, kept.
    #[must_use]
    pub const fn new(product: Uuid, left: Ordered) -> Self {
        Self { product, left }
    }

    /// The product whose state this row holds.
    #[must_use]
    pub const fn product(&self) -> Uuid {
        self.product
    }

    /// What the order left the product.
    #[must_use]
    pub const fn left(&self) -> &Ordered {
        &self.left
    }
}

impl Kept for StopRow {
    type Column = StopColumn;
    type Refusal = Refusal;
    type Lookups = ();
    const TABLE: store::table::Kept = store::table::Kept::ProductStops;

    /// None: the stop states are read whole, when the host starts (`Table::every`).
    fn lookups() -> Self::Lookups {}

    fn columns() -> Vec<Column<Self::Column>> {
        vec![Column::always(StopColumn::Product, Kind::Id), Column::always(StopColumn::Stopped, Kind::Flag)]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let stopped = match self.left {
            Ordered::Stopped => true,
            Ordered::Restored => false,
        };
        Ok(vec![Cell::Id(self.product), Cell::Flag(stopped)])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let product = cells.id(&StopColumn::Product)?;
        let left = if cells.flag(&StopColumn::Stopped)? { Ordered::Stopped } else { Ordered::Restored };
        Ok(Self { product, left })
    }
}

/// The stop states table in `secrets`, made when absent.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn table(secrets: &PgPool) -> Result<crate::kept::Table<StopRow>, Refusal> {
    crate::kept::made::<StopRow>(secrets).await
}
