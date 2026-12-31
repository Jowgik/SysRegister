//! The front's and host's usage events kept in a product's environment database (defects row 142, gap 1): one append-only kept
//! table, rows carrying product, wall, environment, time and entry, read back in append order and folded by `contract::usage`.

use base::id::Uuid;
use base::refusal::Refusal as BaseRefusal;
use contract::usage::{Entry, Line};
use contract::wire::Environment;
use engine::kept::{Table, made};
use engine::refusal::Refusal;
use sea_query::Iden;
use sqlx::postgres::PgPool;
use store::kept::{Column, First, Kept};
use store::stored::{Cell, Cells, Kind};

/// The columns of the usage rows table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageColumn {
    /// The product whose usage the row counts.
    Product,
    /// The wall the row belongs to.
    Wall,
    /// The environment the row is of.
    Environment,
    /// The time of the event, microseconds since 1970-01-01T00:00:00Z.
    At,
    /// The entry case word.
    Kind,
    /// The additive amount, absent for entries that carry no amount.
    Amount,
    /// The HTTP status, present for an answered request alone.
    Status,
    /// The route's name, present for a gate timeout whose request head named one.
    Route,
}

impl Iden for UsageColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::Wall => store::stored::shared::WALL,
            Self::Environment => "environment",
            Self::At => "at",
            Self::Kind => "kind",
            Self::Amount => "amount",
            Self::Status => "status",
            Self::Route => "route",
        }
    }
}

/// What a usage row counts: one wall's requests, which the front knows, or the whole product, whose processes and connections the host
/// counts with no wall to name (its wakes, pauses, CPU, bytes and gate timeouts).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counting {
    /// The whole product: the row states its wall absent.
    Product,
    /// One wall of the product.
    Wall(Uuid),
}

/// One usage row kept in a product's environment database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRecord {
    product: Uuid,
    counting: Counting,
    environment: Environment,
    at_micros: i64,
    entry: Entry,
    route: Option<String>,
}

impl UsageRecord {
    /// A row of `product` in the database of `environment` at `at_micros` for `entry`, counting what `counting` names.
    #[must_use]
    pub const fn new(product: Uuid, counting: Counting, environment: Environment, at_micros: i64, entry: Entry) -> Self {
        Self { product, counting, environment, at_micros, entry, route: None }
    }

    /// As `new`, with the request route's name `route`, when the row counts a gate timeout and its request head named one.
    #[must_use]
    pub fn new_routed(product: Uuid, counting: Counting, environment: Environment, at_micros: i64, entry: Entry, route: Option<String>) -> Self {
        Self { product, counting, environment, at_micros, entry, route }
    }

    /// The product.
    #[must_use]
    pub const fn product(&self) -> Uuid {
        self.product
    }

    /// What the row counts.
    #[must_use]
    pub const fn counting(&self) -> &Counting {
        &self.counting
    }

    /// The environment.
    #[must_use]
    pub const fn environment(&self) -> &Environment {
        &self.environment
    }

    /// The event time.
    #[must_use]
    pub const fn at_micros(&self) -> i64 {
        self.at_micros
    }

    /// The entry.
    #[must_use]
    pub const fn entry(&self) -> &Entry {
        &self.entry
    }

    /// The request route's name, when the row states one.
    #[must_use]
    pub fn route(&self) -> Option<&str> {
        self.route.as_deref()
    }
}

/// The kind word of `entry` and its optional amount and status.
fn parts(entry: &Entry) -> (&'static str, Option<u64>, Option<u16>) {
    match entry {
        Entry::Wake => ("wake", None, None),
        Entry::Pause => ("pause", None, None),
        Entry::CpuSeconds(amount) => ("cpu", Some(*amount), None),
        Entry::EgressBytes(amount) => ("egress", Some(*amount), None),
        Entry::IngressBytes(amount) => ("ingress", Some(*amount), None),
        Entry::Reads(amount) => ("reads", Some(*amount), None),
        Entry::Acts(amount) => ("acts", Some(*amount), None),
        Entry::Writes(amount) => ("writes", Some(*amount), None),
        Entry::HeadStoreBytes(amount) => ("head", Some(*amount), None),
        Entry::Answered(status) => ("answered", None, Some(*status)),
        Entry::GateTimeouts(amount) => ("timeout", Some(*amount), None),
    }
}

fn environment_word(environment: &Environment) -> &'static str {
    match environment {
        Environment::Sandbox => "sandbox",
        Environment::Live => "live",
    }
}

fn environment_of(word: &str) -> Result<Environment, BaseRefusal> {
    if word == "sandbox" {
        Ok(Environment::Sandbox)
    } else if word == "live" {
        Ok(Environment::Live)
    } else {
        Err(BaseRefusal::StoredKindMismatch)
    }
}

impl Kept for UsageRecord {
    type Column = UsageColumn;
    type Refusal = Refusal;
    type Lookups = ([UsageColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::UsageRows;

    fn lookups() -> Self::Lookups {
        ([UsageColumn::Product],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(UsageColumn::Product, Kind::Id),
            Column::may_be_absent(UsageColumn::Wall, Kind::Id),
            Column::always(UsageColumn::Environment, Kind::Text),
            Column::always(UsageColumn::At, Kind::Time),
            Column::always(UsageColumn::Kind, Kind::Text),
            Column::may_be_absent(UsageColumn::Amount, Kind::Int),
            Column::may_be_absent(UsageColumn::Status, Kind::Int),
            Column::may_be_absent(UsageColumn::Route, Kind::Text),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        vec![Column::may_be_absent(UsageColumn::Route, Kind::Text)]
    }

    fn cells(&self) -> Result<Vec<Cell>, BaseRefusal> {
        let (kind, amount, status) = parts(&self.entry);
        let amount = match amount {
            Some(value) => Cell::Int(i64::try_from(value).map_err(|_wide| BaseRefusal::StoredKindMismatch)?),
            None => Cell::Absent(Kind::Int),
        };
        let status = match status {
            Some(value) => Cell::Int(i64::from(value)),
            None => Cell::Absent(Kind::Int),
        };
        let wall = match &self.counting {
            Counting::Wall(wall) => Cell::Id(*wall),
            Counting::Product => Cell::Absent(Kind::Id),
        };
        Ok(vec![
            Cell::Id(self.product),
            wall,
            Cell::Text(String::from(environment_word(&self.environment))),
            Cell::Time(self.at_micros),
            Cell::Text(String::from(kind)),
            amount,
            status,
            match &self.route {
                Some(route) => Cell::Text(route.clone()),
                None => Cell::Absent(Kind::Text),
            },
        ])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let product = cells.id(&UsageColumn::Product)?;
        let counting = match cells.id_or_absent(&UsageColumn::Wall)? {
            Some(wall) => Counting::Wall(wall),
            None => Counting::Product,
        };
        let environment = environment_of(cells.text(&UsageColumn::Environment)?).map_err(Refusal::Unit)?;
        let at_micros = cells.time(&UsageColumn::At)?;
        let kind = cells.text(&UsageColumn::Kind)?;
        let amount = cells.int_or_absent(&UsageColumn::Amount)?;
        let status = cells.int_or_absent(&UsageColumn::Status)?;
        let route = cells.text_or_absent(&UsageColumn::Route)?.map(str::to_owned);
        let amount_value = |present: Option<i64>| -> Result<u64, Refusal> {
            match present {
                Some(value) => u64::try_from(value).map_err(|_negative| Refusal::Unit(BaseRefusal::StoredKindMismatch)),
                None => Err(Refusal::Unit(BaseRefusal::StoredKindMismatch)),
            }
        };
        let absent = |present: Option<i64>| -> Result<(), Refusal> {
            match present {
                None => Ok(()),
                Some(_value) => Err(Refusal::Unit(BaseRefusal::StoredKindMismatch)),
            }
        };
        let entry = if kind == "wake" {
            absent(amount)?;
            absent(status)?;
            Entry::Wake
        } else if kind == "pause" {
            absent(amount)?;
            absent(status)?;
            Entry::Pause
        } else if kind == "cpu" {
            absent(status)?;
            Entry::CpuSeconds(amount_value(amount)?)
        } else if kind == "egress" {
            absent(status)?;
            Entry::EgressBytes(amount_value(amount)?)
        } else if kind == "ingress" {
            absent(status)?;
            Entry::IngressBytes(amount_value(amount)?)
        } else if kind == "reads" {
            absent(status)?;
            Entry::Reads(amount_value(amount)?)
        } else if kind == "acts" {
            absent(status)?;
            Entry::Acts(amount_value(amount)?)
        } else if kind == "writes" {
            absent(status)?;
            Entry::Writes(amount_value(amount)?)
        } else if kind == "head" {
            absent(status)?;
            Entry::HeadStoreBytes(amount_value(amount)?)
        } else if kind == "timeout" {
            absent(status)?;
            Entry::GateTimeouts(amount_value(amount)?)
        } else if kind == "answered" {
            absent(amount)?;
            match status {
                Some(value) => Entry::Answered(u16::try_from(value).map_err(|_wide| Refusal::Unit(BaseRefusal::StoredKindMismatch))?),
                None => return Err(Refusal::Unit(BaseRefusal::StoredKindMismatch)),
            }
        } else {
            return Err(Refusal::Unit(BaseRefusal::StoredKindMismatch));
        };
        Ok(Self { product, counting, environment, at_micros, entry, route })
    }
}

/// The usage rows table of one environment database, made once at front or host start.
///
/// # Errors
/// The database's refusal, typed.
pub async fn store(pool: PgPool) -> Result<Table<UsageRecord>, Refusal> {
    made::<UsageRecord>(&pool).await
}

/// `record` appended to `rows`.
///
/// # Errors
/// The database's refusal, typed.
pub async fn record(rows: &Table<UsageRecord>, record: &UsageRecord) -> Result<(), Refusal> {
    rows.append(record).await
}

/// Every row of `product` in `rows`, in append order.
///
/// # Errors
/// The database's refusal, typed.
pub async fn rows(rows: &Table<UsageRecord>, product: Uuid) -> Result<Vec<UsageRecord>, Refusal> {
    rows.read(First::Index, [Cell::Id(product)]).await
}

/// The lines `wall` of `product` is answered from, in append order, for folding: its own rows, and the rows that count the whole product.
/// No row of another wall is among them.
///
/// # Errors
/// The database's refusal, typed.
pub async fn lines(rows: &Table<UsageRecord>, product: Uuid, wall: Uuid) -> Result<Vec<Line>, Refusal> {
    let mut lines = Vec::new();
    for row in self::rows(rows, product).await? {
        let answers = match row.counting {
            Counting::Product => true,
            Counting::Wall(of) => of == wall,
        };
        if answers {
            lines.push(Line::new(row.at_micros, row.entry));
        }
    }
    Ok(lines)
}
