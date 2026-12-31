//! What each product was given on its host, kept in the secrets database (founder, 2026-12-28: "C"): the number of its system user, the
//! port of its own Postgres server and the port of its gate, with the word of its server's size. The host reads the rows when it starts,
//! with no plane to ask; a product's latest row is what it holds.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Iden;
use sqlx::postgres::PgPool;
use std::num::{NonZeroU16, NonZeroU32};
use store::kept::{Column, First, Kept};
use store::stored::{Cell, Cells, Kind};

/// The numbers a product was given on its host: no other product of the host holds one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allocation {
    user: NonZeroU32,
    server_port: NonZeroU16,
    gate_port: NonZeroU16,
}

impl Allocation {
    /// The system user `user`, the server's port `server_port` and the gate's port `gate_port`; none when the two ports are one, which a
    /// server and a gate cannot both bind.
    #[must_use]
    pub fn new(user: NonZeroU32, server_port: NonZeroU16, gate_port: NonZeroU16) -> Option<Self> {
        if server_port == gate_port { None } else { Some(Self { user, server_port, gate_port }) }
    }

    /// The numbers as a row holds them, read back.
    ///
    /// # Errors
    /// `StoredKindMismatch` for a number no product can be given, and for two ports that are one.
    pub fn read(user: i64, server_port: i64, gate_port: i64) -> Result<Self, UnitRefusal> {
        let port = |held: i64| NonZeroU16::try_from(u16::try_from(held).map_err(|_wide| UnitRefusal::StoredKindMismatch)?).map_err(|_zero| UnitRefusal::StoredKindMismatch);
        let user = NonZeroU32::try_from(u32::try_from(user).map_err(|_wide| UnitRefusal::StoredKindMismatch)?).map_err(|_zero| UnitRefusal::StoredKindMismatch)?;
        Self::new(user, port(server_port)?, port(gate_port)?).ok_or(UnitRefusal::StoredKindMismatch)
    }

    /// The numbers as a row holds them: the user, the server's port, then the gate's.
    #[must_use]
    pub fn cells(&self) -> [Cell; 3] {
        [Cell::Int(i64::from(self.user.get())), Cell::Int(i64::from(self.server_port.get())), Cell::Int(i64::from(self.gate_port.get()))]
    }

    /// The number of the product's system user.
    #[must_use]
    pub const fn user(&self) -> NonZeroU32 {
        self.user
    }

    /// The port the product's own Postgres server listens on.
    #[must_use]
    pub const fn server_port(&self) -> NonZeroU16 {
        self.server_port
    }

    /// The port the product's gate is bound on.
    #[must_use]
    pub const fn gate_port(&self) -> NonZeroU16 {
        self.gate_port
    }

    /// Whether `port` is one of the two ports.
    #[must_use]
    pub fn binds(&self, port: NonZeroU16) -> bool {
        self.server_port == port || self.gate_port == port
    }

    /// Whether two products of one host given these could not both run: one user, or a port of the one that is a port of the other.
    #[must_use]
    pub fn clashes(&self, other: &Self) -> bool {
        self.user == other.user || self.binds(other.server_port) || self.binds(other.gate_port)
    }
}

/// The columns of the product allocations table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllocationColumn {
    /// The product the numbers are given to.
    Product,
    /// Its system user.
    SystemUser,
    /// Its server's port.
    ServerPort,
    /// Its gate's port.
    GatePort,
    /// The word of its server's size.
    Size,
}

impl Iden for AllocationColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::SystemUser => "system_user",
            Self::ServerPort => "server_port",
            Self::GatePort => "gate_port",
            Self::Size => "size",
        }
    }
}

/// One appended row: what a product holds from then on, all of it in the one insert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationRow {
    product: Uuid,
    allocation: Allocation,
    size: String,
}

impl AllocationRow {
    /// `allocation` given to `product`, whose server is of the size the word `size` names.
    #[must_use]
    pub const fn new(product: Uuid, allocation: Allocation, size: String) -> Self {
        Self { product, allocation, size }
    }

    /// The product.
    #[must_use]
    pub const fn product(&self) -> Uuid {
        self.product
    }

    /// Its numbers.
    #[must_use]
    pub const fn allocation(&self) -> &Allocation {
        &self.allocation
    }

    /// The word of its server's size.
    #[must_use]
    pub fn size(&self) -> &str {
        &self.size
    }
}

impl Kept for AllocationRow {
    type Column = AllocationColumn;
    type Refusal = Refusal;
    type Lookups = ([AllocationColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::ProductAllocations;

    fn lookups() -> Self::Lookups {
        ([AllocationColumn::Product],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(AllocationColumn::Product, Kind::Id),
            Column::always(AllocationColumn::SystemUser, Kind::Int),
            Column::always(AllocationColumn::ServerPort, Kind::Int),
            Column::always(AllocationColumn::GatePort, Kind::Int),
            Column::always(AllocationColumn::Size, Kind::Text),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let [user, server_port, gate_port] = self.allocation.cells();
        Ok(vec![Cell::Id(self.product), user, server_port, gate_port, Cell::Text(self.size.clone())])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let product = cells.id(&AllocationColumn::Product)?;
        let allocation = Allocation::read(cells.int(&AllocationColumn::SystemUser)?, cells.int(&AllocationColumn::ServerPort)?, cells.int(&AllocationColumn::GatePort)?)?;
        let size = cells.text(&AllocationColumn::Size)?.to_owned();
        Ok(Self { product, allocation, size })
    }
}

/// The product allocations table in `secrets`, made when absent.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn table(secrets: &PgPool) -> Result<crate::kept::Table<AllocationRow>, Refusal> {
    crate::kept::made::<AllocationRow>(secrets).await
}

/// `product`'s latest row, what it holds now; none when no row is kept.
///
/// # Errors
/// The database library's refusal, typed; the refusal of stored numbers no product can be given.
pub async fn of(table: &crate::kept::Table<AllocationRow>, product: Uuid) -> Result<Option<AllocationRow>, Refusal> {
    Ok(table.read(First::Index, [Cell::Id(product)]).await?.last().cloned())
}
