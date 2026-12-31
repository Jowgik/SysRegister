//! The keys a product's backups are sealed under (ADR 0013: "encrypted by the host before it leaves the machine, under a per-product
//! key from the key service"). They are kept in a database of their own, on a machine of its own (founder, 2026-12-17: "we can use a nano
//! ipv4 for the keys"), never in the product's databases, which the backup holds, nor in the bucket, which holds only ciphertext.
//!
//! A product may have more than one key: every sealed object names the key that sealed it, so a key drawn later opens nothing earlier and
//! no earlier key is replaced.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Iden;
use sqlx::postgres::PgPool;
use store::kept::{Column, First, Kept};
use store::stored::{Cell, Cells, Kind};
use zeroize::Zeroizing;

/// The columns of the backup keys table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupKeyColumn {
    /// The key's id, which every object it seals names.
    Key,
    /// The product whose backups the key seals.
    Product,
    /// The key's 32 bytes.
    Secret,
}

impl Iden for BackupKeyColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "key",
            Self::Product => "product",
            Self::Secret => "secret",
        }
    }
}

/// One product's backup key, wiped when dropped; `Debug` shows none of its bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct BackupKeyRow {
    key: Uuid,
    product: Uuid,
    secret: Zeroizing<[u8; 32]>,
}

impl std::fmt::Debug for BackupKeyRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackupKeyRow").field("key", &self.key).field("product", &self.product).field("secret", &"redacted").finish()
    }
}

impl BackupKeyRow {
    /// The key `key` of `product`, whose bytes are `secret`.
    #[must_use]
    pub const fn new(key: Uuid, product: Uuid, secret: Zeroizing<[u8; 32]>) -> Self {
        Self { key, product, secret }
    }

    /// The key's id.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The product whose backups the key seals.
    #[must_use]
    pub const fn product(&self) -> Uuid {
        self.product
    }

    /// The key's bytes.
    #[must_use]
    pub const fn secret(&self) -> &Zeroizing<[u8; 32]> {
        &self.secret
    }
}

impl Kept for BackupKeyRow {
    type Column = BackupKeyColumn;
    type Refusal = Refusal;
    type Lookups = ([BackupKeyColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::BackupKeys;

    fn lookups() -> Self::Lookups {
        ([BackupKeyColumn::Product],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(BackupKeyColumn::Key, Kind::Id),
            Column::always(BackupKeyColumn::Product, Kind::Id),
            Column::always(BackupKeyColumn::Secret, Kind::Leaf),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.key), Cell::Id(self.product), Cell::Leaf(*self.secret)])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let key = cells.id(&BackupKeyColumn::Key)?;
        let product = cells.id(&BackupKeyColumn::Product)?;
        let secret = Zeroizing::new(cells.leaf(&BackupKeyColumn::Secret)?);
        Ok(Self { key, product, secret })
    }
}

/// The backup keys table in the key database `keys`, made when absent.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn table(keys: &PgPool) -> Result<crate::kept::Table<BackupKeyRow>, Refusal> {
    crate::kept::made::<BackupKeyRow>(keys).await
}

/// The keys `table` keeps for `product`, in the order they were drawn.
///
/// # Errors
/// The database library's refusal, typed; the refusal of a stored key that is not 32 bytes.
pub async fn of(table: &crate::kept::Table<BackupKeyRow>, product: Uuid) -> Result<Vec<BackupKeyRow>, Refusal> {
    table.read(First::Index, [Cell::Id(product)]).await
}
