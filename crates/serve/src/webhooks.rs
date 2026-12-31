//! The webhook store of a wall's environment database (ADR 0014; founder, 2026-12-17: "we should not use file."):
//! three append-only kept tables, endpoints, deliveries and enables, each read in the order it was appended.

use base::id::Uuid;
use base::refusal::Refusal as BaseRefusal;
use contract::service::LineFault;
use contract::webhook::{Address, Delivered, WebhookLine};
use engine::kept::{Table, made};
use engine::refusal::Refusal;
use sea_query::Iden;
use sqlx::postgres::PgPool;
use store::kept::{Column, First, Kept, Second};
use store::stored::{Cell, Cells, Kind};
use std::collections::BTreeSet;

/// The columns of the webhook endpoints table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndpointColumn {
    /// The wall the endpoint is registered for.
    Wall,
    /// The endpoint id.
    Id,
    /// The endpoint address text.
    Url,
    /// The signing key id.
    SigningKeyId,
}

impl Iden for EndpointColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => store::stored::shared::WALL,
            Self::Id => "id",
            Self::Url => "url",
            Self::SigningKeyId => "signing_key_id",
        }
    }
}

/// The columns of the webhook deliveries table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryColumn {
    /// The wall the delivery is for.
    Wall,
    /// The endpoint delivered to.
    Endpoint,
    /// The delivery time, microseconds since the epoch.
    At,
    /// The delivery outcome word.
    Outcome,
    /// The last HTTP status, absent when no answer came.
    HttpStatus,
    /// The attempt count.
    Attempts,
}

impl Iden for DeliveryColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => store::stored::shared::WALL,
            Self::Endpoint => "endpoint",
            Self::At => "at",
            Self::Outcome => "outcome",
            Self::HttpStatus => "http_status",
            Self::Attempts => "attempts",
        }
    }
}

/// One registered webhook endpoint, as the store keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointRecord {
    wall: Uuid,
    id: Uuid,
    url: String,
    signing_key_id: Uuid,
}

impl EndpointRecord {
    /// An endpoint registered for `wall`, with its address text `url` and signing key id.
    #[must_use]
    pub fn new(wall: Uuid, id: Uuid, url: String, signing_key_id: Uuid) -> Self {
        Self { wall, id, url, signing_key_id }
    }

    /// The wall the endpoint is registered for.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The endpoint id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The address text.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The signing key id.
    #[must_use]
    pub const fn signing_key_id(&self) -> Uuid {
        self.signing_key_id
    }
}

/// One recorded webhook delivery attempt outcome, as the store keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryRecord {
    wall: Uuid,
    endpoint: Uuid,
    at: i64,
    outcome: Delivered,
    http_status: Option<u16>,
    attempts: u32,
}

impl DeliveryRecord {
    /// One delivery outcome for `endpoint` of `wall`, at `at`, with its status and attempt count.
    #[must_use]
    pub const fn new(wall: Uuid, endpoint: Uuid, at: i64, outcome: Delivered, http_status: Option<u16>, attempts: u32) -> Self {
        Self { wall, endpoint, at, outcome, http_status, attempts }
    }

    /// The endpoint delivered to.
    #[must_use]
    pub const fn endpoint(&self) -> Uuid {
        self.endpoint
    }

    /// The delivery time in microseconds since the epoch.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }

    /// The outcome.
    #[must_use]
    pub const fn outcome(&self) -> &Delivered {
        &self.outcome
    }

    /// The last HTTP status, none when no answer came.
    #[must_use]
    pub const fn http_status(&self) -> Option<u16> {
        self.http_status
    }

    /// How many attempts the delivery took.
    #[must_use]
    pub const fn attempts(&self) -> u32 {
        self.attempts
    }
}

impl Kept for EndpointRecord {
    type Column = EndpointColumn;
    type Refusal = Refusal;
    type Lookups = ([EndpointColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::WebhookEndpoints;

    fn lookups() -> Self::Lookups {
        ([EndpointColumn::Wall],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(EndpointColumn::Wall, Kind::Id),
            Column::always(EndpointColumn::Id, Kind::Id),
            Column::always(EndpointColumn::Url, Kind::Text),
            Column::always(EndpointColumn::SigningKeyId, Kind::Id),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, BaseRefusal> {
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.id), Cell::Text(self.url.clone()), Cell::Id(self.signing_key_id)])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&EndpointColumn::Wall)?;
        let id = cells.id(&EndpointColumn::Id)?;
        let url = cells.text(&EndpointColumn::Url)?;
        let _parsed = Address::parse(url).map_err(|_refused| Refusal::Unit(BaseRefusal::StoredKindMismatch))?;
        let signing_key_id = cells.id(&EndpointColumn::SigningKeyId)?;
        Ok(Self { wall, id, url: String::from(url), signing_key_id })
    }
}

impl Kept for DeliveryRecord {
    type Column = DeliveryColumn;
    type Refusal = Refusal;
    type Lookups = ([DeliveryColumn; 1], [DeliveryColumn; 2]);
    const TABLE: store::table::Kept = store::table::Kept::WebhookDeliveries;

    /// A wall's deliveries (`Store::deliveries`), and those of one of its endpoints (`Store::enable`).
    fn lookups() -> Self::Lookups {
        ([DeliveryColumn::Wall], [DeliveryColumn::Wall, DeliveryColumn::Endpoint])
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(DeliveryColumn::Wall, Kind::Id),
            Column::always(DeliveryColumn::Endpoint, Kind::Id),
            Column::always(DeliveryColumn::At, Kind::Time),
            Column::always(DeliveryColumn::Outcome, Kind::Text),
            Column::may_be_absent(DeliveryColumn::HttpStatus, Kind::Int),
            Column::always(DeliveryColumn::Attempts, Kind::Int),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, BaseRefusal> {
        let status = match self.http_status {
            Some(status) => Cell::Int(i64::from(status)),
            None => Cell::Absent(Kind::Int),
        };
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Id(self.endpoint),
            Cell::Time(self.at),
            Cell::Text(String::from(self.outcome.word())),
            status,
            Cell::Int(i64::from(self.attempts)),
        ])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&DeliveryColumn::Wall)?;
        let endpoint = cells.id(&DeliveryColumn::Endpoint)?;
        let at = cells.time(&DeliveryColumn::At)?;
        let outcome_word = cells.text(&DeliveryColumn::Outcome)?;
        let outcome = if outcome_word == "delivered" {
            Delivered::Delivered
        } else if outcome_word == "failed" {
            Delivered::Failed
        } else {
            return Err(Refusal::Unit(BaseRefusal::StoredKindMismatch));
        };
        let http_status = match cells.int_or_absent(&DeliveryColumn::HttpStatus)? {
            Some(status) => Some(u16::try_from(status).map_err(|_outside| Refusal::Unit(BaseRefusal::StoredKindMismatch))?),
            None => None,
        };
        let attempts = u32::try_from(cells.int(&DeliveryColumn::Attempts)?).map_err(|_outside| Refusal::Unit(BaseRefusal::StoredKindMismatch))?;
        Ok(Self { wall, endpoint, at, outcome, http_status, attempts })
    }
}

/// The columns of the webhook enables table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnableColumn {
    /// The wall the endpoint is registered for.
    Wall,
    /// The endpoint enabled.
    Endpoint,
    /// The time of the enable, microseconds since the epoch.
    At,
    /// How many deliveries of the endpoint the store held when it was enabled.
    After,
}

impl Iden for EnableColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => store::stored::shared::WALL,
            Self::Endpoint => "endpoint",
            Self::At => "at",
            Self::After => "after_deliveries",
        }
    }
}

/// One enable of an endpoint by its developer (founder, 2026-12-15: "B, user may enable webhook after fixing"), as the store keeps it.
/// It names how many deliveries of the endpoint stood before it, so a replay of the store places it among them the same each time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnableRecord {
    wall: Uuid,
    endpoint: Uuid,
    at: i64,
    after: i64,
}

impl EnableRecord {
    /// The endpoint enabled.
    #[must_use]
    pub const fn endpoint(&self) -> Uuid {
        self.endpoint
    }

    /// The time of the enable, microseconds since the epoch.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }

    /// How many deliveries of the endpoint stood before the enable.
    #[must_use]
    pub const fn after(&self) -> i64 {
        self.after
    }
}

impl Kept for EnableRecord {
    type Column = EnableColumn;
    type Refusal = Refusal;
    type Lookups = ([EnableColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::WebhookEnables;

    fn lookups() -> Self::Lookups {
        ([EnableColumn::Wall],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(EnableColumn::Wall, Kind::Id),
            Column::always(EnableColumn::Endpoint, Kind::Id),
            Column::always(EnableColumn::At, Kind::Time),
            Column::always(EnableColumn::After, Kind::Int),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, BaseRefusal> {
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.endpoint), Cell::Time(self.at), Cell::Int(self.after)])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&EnableColumn::Wall)?;
        let endpoint = cells.id(&EnableColumn::Endpoint)?;
        let at = cells.time(&EnableColumn::At)?;
        let after = cells.int(&EnableColumn::After)?;
        Ok(Self { wall, endpoint, at, after })
    }
}

/// Why an enable was not kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unenabled {
    /// The store registers no such endpoint for the wall.
    Unregistered(Uuid),
    /// The store refused.
    Store(Refusal),
}

/// The webhook store of one environment database: its endpoints, deliveries and enables tables, made once at front start.
#[derive(Debug, Clone)]
pub struct Store {
    endpoints: Table<EndpointRecord>,
    deliveries: Table<DeliveryRecord>,
    enables: Table<EnableRecord>,
}

impl Store {
    /// The store over `records`, making its three tables when absent.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn made(pool: PgPool) -> Result<Self, Refusal> {
        let endpoints = made::<EndpointRecord>(&pool).await?;
        let deliveries = made::<DeliveryRecord>(&pool).await?;
        let enables = made::<EnableRecord>(&pool).await?;
        Ok(Self { endpoints, deliveries, enables })
    }

    /// The endpoint `endpoint` of `wall` enabled by its developer at `at`, microseconds since the epoch: the enable appended after the
    /// deliveries the store holds of it. A disabled endpoint takes no delivery, so an enable of one stands after its last; an enable of
    /// an endpoint that stands enabled changes nothing of its standing (`control::delivery::endpoints`), so the same order sent again
    /// answers the same.
    ///
    /// # Errors
    /// `Unregistered` when the store registers no such endpoint for the wall; `Store` for the store's refusal.
    pub async fn enable(&self, wall: Uuid, endpoint: Uuid, at: i64) -> Result<EnableRecord, Unenabled> {
        if !self.endpoints(wall).await.map_err(Unenabled::Store)?.iter().any(|registered| registered.id() == endpoint) {
            return Err(Unenabled::Unregistered(endpoint));
        }
        let held = self.deliveries.read(Second::Index, [Cell::Id(wall), Cell::Id(endpoint)]).await.map_err(Unenabled::Store)?;
        let after = i64::try_from(held.len()).map_err(|_beyond| Unenabled::Store(Refusal::ValueOutOfRange))?;
        let enable = EnableRecord { wall, endpoint, at, after };
        self.enables.append(&enable).await.map_err(Unenabled::Store)?;
        Ok(enable)
    }

    /// Every endpoint of the environment, whichever its wall, in the order appended: read once, when the front starts.
    ///
    /// # Errors
    /// The database library's refusal, typed; a stored row's refusal.
    pub async fn registered(&self) -> Result<Vec<EndpointRecord>, Refusal> {
        self.endpoints.every().await
    }

    /// The enables of the endpoints of `wall`, in the order appended.
    ///
    /// # Errors
    /// The database library's refusal, typed; a stored row's refusal.
    pub async fn enables(&self, wall: Uuid) -> Result<Vec<EnableRecord>, Refusal> {
        self.enables.read(First::Index, [Cell::Id(wall)]).await
    }

    /// `endpoint` appended.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn register(&self, endpoint: &EndpointRecord) -> Result<(), Refusal> {
        self.endpoints.append(endpoint).await
    }

    /// The endpoints registered for `wall`, in the order appended.
    ///
    /// # Errors
    /// The database library's refusal, typed; a stored row's refusal.
    pub async fn endpoints(&self, wall: Uuid) -> Result<Vec<EndpointRecord>, Refusal> {
        self.endpoints.read(First::Index, [Cell::Id(wall)]).await
    }

    /// The delivery records of `wall`, in the order appended.
    ///
    /// # Errors
    /// The database library's refusal, typed; a stored row's refusal.
    pub async fn deliveries(&self, wall: Uuid) -> Result<Vec<DeliveryRecord>, Refusal> {
        self.deliveries.read(First::Index, [Cell::Id(wall)]).await
    }

    /// `record` appended.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn record(&self, record: &DeliveryRecord) -> Result<(), Refusal> {
        self.deliveries.append(record).await
    }
}

/// Why an import stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unimported {
    /// A line is not a `WebhookLine`: its number, counted from 1, and the JSON error's category.
    LineUnread(LineFault),
    /// The lines left to other environments are more than a `usize` counts: the number of the line that passed it, counted from 1.
    LeftBeyondCount(usize),
    /// The store already holds records of this wall: a wall is imported once, into a store that holds none of it.
    Held(Uuid),
    /// The store refused.
    Store(Refusal),
}

/// What an import moved, and what it left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    endpoints: usize,
    deliveries: usize,
    left: usize,
}

impl Imported {
    /// The endpoint lines written to the store.
    #[must_use]
    pub const fn endpoints(&self) -> usize {
        self.endpoints
    }

    /// The delivery lines written to the store.
    #[must_use]
    pub const fn deliveries(&self) -> usize {
        self.deliveries
    }

    /// The lines of walls not named, left to the import of their own environment.
    #[must_use]
    pub const fn left(&self) -> usize {
        self.left
    }
}

/// The lines of `text`, a retired webhook file (`contract::webhook::file`), written to `store` in the order they were appended, for
/// the walls of `walls` alone: those are the walls of the environment whose database `store` is in, as the operator names them. Every
/// line is read before any is written, and a wall the store already holds a record of is refused, so an import is never written
/// twice. The file is not changed; the operator retires it once the import is read back. Run it before the host's new front serves the
/// product, so no endpoint is registered between the check and the write.
///
/// # Errors
/// `LineUnread` for a line that is not a `WebhookLine`; `LeftBeyondCount` for more lines left than are counted; `Held` for a wall the store already holds; `Store` for the store's refusal.
pub async fn import(store: &Store, text: &str, walls: &BTreeSet<Uuid>) -> Result<Imported, Unimported> {
    let (mut endpoints, mut deliveries, mut left) = (Vec::new(), Vec::new(), 0_usize);
    for (number, written) in (1_usize..).zip(text.lines()) {
        if written.is_empty() {
            continue;
        }
        match serde_json::from_str::<WebhookLine>(written).map_err(|unread| Unimported::LineUnread(LineFault::new(number, unread.classify())))? {
            WebhookLine::Endpoint { wall, id, url, signing_key_id } => {
                if walls.contains(&wall) {
                    endpoints.push(EndpointRecord::new(wall, id, String::from(url.as_str()), signing_key_id));
                } else {
                    left = left.checked_add(1).ok_or(Unimported::LeftBeyondCount(number))?;
                }
            }
            WebhookLine::Delivery { wall, endpoint, at, outcome, http_status, attempts } => {
                if walls.contains(&wall) {
                    deliveries.push(DeliveryRecord::new(wall, endpoint, at, outcome, http_status, attempts));
                } else {
                    left = left.checked_add(1).ok_or(Unimported::LeftBeyondCount(number))?;
                }
            }
        }
    }
    for wall in walls {
        if !store.endpoints(*wall).await.map_err(Unimported::Store)?.is_empty() || !store.deliveries(*wall).await.map_err(Unimported::Store)?.is_empty() {
            return Err(Unimported::Held(*wall));
        }
    }
    for endpoint in &endpoints {
        store.register(endpoint).await.map_err(Unimported::Store)?;
    }
    for delivery in &deliveries {
        store.record(delivery).await.map_err(Unimported::Store)?;
    }
    Ok(Imported { endpoints: endpoints.len(), deliveries: deliveries.len(), left })
}
