//! Where each product's databases stand on its host, kept in the secrets database (design.md E6, docs/defects.md row 150): one row
//! appended when the host makes them, and one when it moves them. The latest row is the one source of where they are.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Iden;
use sqlx::postgres::PgPool;
use store::kept::{Column, First, Kept};
use store::stored::{Cell, Cells, Kind};

/// The columns of the product stands table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StandsColumn {
    /// The product whose databases the row is of.
    Product,
    /// When they came to stand there, or were found there, in microseconds since 1970.
    At,
    /// The word of where they stand.
    Stands,
}

impl Iden for StandsColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::At => "at",
            Self::Stands => "stands",
        }
    }
}

/// Where a product's databases stand. The enum is closed, so a caller matches every case.
#[derive(Debug, Clone,PartialEq, Eq)]
pub enum Stands {
    /// On the host's one shared Postgres, beside other products' (what design.md E6 ends).
    Shared,
    /// On Postgres of the product's own.
    Own,
}

impl Stands {
    /// The word the row holds.
    const fn word(&self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Own => "own",
        }
    }

    /// The case a stored word names; a word that names none is refused, and none stands in for it.
    fn read(word: &str) -> Result<Self, UnitRefusal> {
        if word == Self::Shared.word() {
            Ok(Self::Shared)
        } else if word == Self::Own.word() {
            Ok(Self::Own)
        } else {
            Err(UnitRefusal::StoredKindMismatch)
        }
    }
}

/// One appended row: where a product's databases stand from `at` on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandsRow {
    product: Uuid,
    at: i64,
    stands: Stands,
}

impl StandsRow {
    /// `product`'s databases standing at `stands` from `at` on, in microseconds since 1970.
    #[must_use]
    pub const fn new(product: Uuid, at: i64, stands: Stands) -> Self {
        Self { product, at, stands }
    }

    /// The product.
    #[must_use]
    pub const fn product(&self) -> Uuid {
        self.product
    }

    /// From when, in microseconds since 1970.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }

    /// Where its databases stand.
    #[must_use]
    pub fn stands(&self) -> Stands {
        self.stands.clone()
    }
}

impl Kept for StandsRow {
    type Column = StandsColumn;
    type Refusal = Refusal;
    type Lookups = ([StandsColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::ProductStands;

    fn lookups() -> Self::Lookups {
        ([StandsColumn::Product],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![Column::always(StandsColumn::Product, Kind::Id), Column::always(StandsColumn::At, Kind::Time), Column::always(StandsColumn::Stands, Kind::Text)]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.product), Cell::Time(self.at), Cell::Text(self.stands.word().to_owned())])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let product = cells.id(&StandsColumn::Product)?;
        let at = cells.time(&StandsColumn::At)?;
        let stands = Stands::read(cells.text(&StandsColumn::Stands)?)?;
        Ok(Self { product, at, stands })
    }
}

/// The product stands table in `secrets`, made when absent.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn table(secrets: &PgPool) -> Result<crate::kept::Table<StandsRow>, Refusal> {
    crate::kept::made::<StandsRow>(secrets).await
}

/// Where `product`'s databases stand now, its latest row's; none when no row is kept.
///
/// # Errors
/// The database library's refusal, typed; the refusal of a stored word that names no place.
pub async fn of(table: &crate::kept::Table<StandsRow>, product: Uuid) -> Result<Option<Stands>, Refusal> {
    Ok(table.read(First::Index, [Cell::Id(product)]).await?.last().map(StandsRow::stands))
}
