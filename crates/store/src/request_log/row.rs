//! One line of the request log, as the store holds it.

use crate::request_log::client::Client;
use crate::request_log::head::Head;
use crate::request_log::names::RequestColumn;
use crate::request_log::request::Request;
use crate::request_log::used::Used;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Sealing, Stored};
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::refusal::Refusal;
use sea_query::{Iden, Index, Table, TableCreateStatement};
use std::marker::PhantomData;

/// One request a proof proved, kept under the wall that proof proved at the database's time: lent by the engine's one write of it
/// (`engine::walls::Walls::log_request`), read back by its one read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestLine<M = Lent> {
    wall: Uuid,
    at: i64,
    request: Request,
    mark: PhantomData<M>,
}

impl RequestLine {
    /// The line of `request`, kept under `wall` at `at`, the database's time.
    #[must_use]
    pub const fn of(wall: Uuid, at: i64, request: Request) -> Self {
        Self { wall, at, request, mark: PhantomData }
    }
}

impl<M> RequestLine<M> {
    /// The wall the request's proof proved.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The database's time the line was kept at, in microseconds since 1970.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }

    /// What the front saw of the request.
    #[must_use]
    pub const fn request(&self) -> &Request {
        &self.request
    }
}

impl<M> Stored for RequestLine<M> {
    type Mark = M;
    type Column = RequestColumn;
    const SEALING: Sealing<Self::Column> = Sealing::Outside;
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        use RequestColumn as C;
        Table::create()
            .table(C::Table)
            .col(Kind::Id.column(C::Wall))
            .col(Kind::Time.column(C::At))
            .col(Kind::Id.column(C::Request))
            .col(Kind::Id.column(C::KeyId))
            .col(Kind::Text.column(C::Method))
            .col(Kind::Text.absent_column(C::Route))
            .col(Kind::Int.column(C::Status))
            .col(Kind::Int.column(C::Took))
            .col(Kind::Id.column(C::Agent))
            .col(Kind::Text.column(C::Sent))
            .col(Kind::Text.absent_column(C::Client))
            .col(Kind::Int.absent_column(C::Count))
            .col(Kind::Int.column(C::Limit))
            .primary_key(Index::create().name(C::Key.unquoted()).col(C::Wall).col(C::At).col(C::Request).col(C::KeyId))
            .to_owned()
    }

    fn columns() -> Vec<RequestColumn> {
        use RequestColumn as C;
        vec![C::Wall, C::At, C::Request, C::KeyId, C::Method, C::Route, C::Status, C::Took, C::Agent, C::Sent, C::Client, C::Count, C::Limit]
    }

    fn cells(&self) -> Result<Vec<Cell>, Refusal> {
        let (request, head) = (&self.request, self.request.head());
        let route = match head.route() {
            Some(route) => Cell::Text(base::text::column(route)?.to_owned()),
            None => Cell::Absent(Kind::Text),
        };
        let client = match head.client().name() {
            Some(name) => Cell::Text(base::text::column(&name)?.to_owned()),
            None => Cell::Absent(Kind::Text),
        };
        let count = match request.used().count() {
            Some(count) => Cell::Int(i64::from(count)),
            None => Cell::Absent(Kind::Int),
        };
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Time(self.at),
            Cell::Id(request.id()),
            Cell::Id(request.key()),
            Cell::Text(base::text::column(head.method())?.to_owned()),
            route,
            Cell::Int(i64::from(request.status())),
            Cell::Int(request.took()),
            Cell::Id(request.agent()),
            Cell::Text(head.client().sent().to_owned()),
            client,
            count,
            Cell::Int(request.used().limit_kept()?),
        ])
    }
}

impl Lends for RequestLine {}

impl Reads for RequestLine<Read> {
    fn read(cells: &dyn Cells<RequestColumn>) -> Result<Self, Refusal> {
        use RequestColumn as C;
        // Each cell is read in the order `columns` names it: the reader walks the row's cells once.
        let (wall, at, id, key) = (cells.id(&C::Wall)?, cells.time(&C::At)?, cells.id(&C::Request)?, cells.id(&C::KeyId)?);
        let method = cells.text(&C::Method)?.to_owned();
        let route = cells.text_or_absent(&C::Route)?.map(str::to_owned);
        let status = u16::try_from(cells.int(&C::Status)?).map_err(|_beyond| Refusal::StoredKindMismatch)?;
        let (took, agent) = (cells.int(&C::Took)?, cells.id(&C::Agent)?);
        let sent = cells.text(&C::Sent)?.to_owned();
        let client = Client::stored(&sent, cells.text_or_absent(&C::Client)?)?;
        let used = Used::stored(cells.int_or_absent(&C::Count)?, cells.int(&C::Limit)?)?;
        let request = Request::of(id, Head::of(method, route, client), status, took, agent, key, used);
        Ok(Self { wall, at, request, mark: PhantomData })
    }
}
