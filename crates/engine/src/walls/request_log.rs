//! The request log of a wall (defects row 142): each request a proof proved on the wall, one line appended under that wall and read
//! back by it, outside the sealed record.

use crate::refusal::Refusal;
use crate::sheet::Sheet;
use crate::store::{Prepared, Walled, database_time};
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::mark::Read;
use sea_query::{Order, Query};
use store::request_log::{Request, RequestColumn, RequestLine};
use store::stored::{Sink, Stored};

impl Walls {
    /// Append the line of `request` to the log of the wall `by` serves, kept at the database's time: one row put on a sheet begun for
    /// that wall and sent in a transaction held to it, whose time is the line's, so row security holds the line to the wall (design.md E6). A line is
    /// never changed or removed.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall; `TextHoldsNul` for text no text column holds; the database
    /// library's refusal, typed.
    pub async fn log_request(&self, by: &Writer, request: Request) -> Result<(), Refusal> {
        let wall = by.wall();
        let mut transaction = Walled::append(&self.pool, wall).await?;
        let at = database_time(transaction.connection()).await?;
        let mut sheet = Sheet::begin(wall, &self.keys, at).await?;
        sheet.put(&RequestLine::of(wall, at, request))?;
        sheet.send(transaction).await
    }

    /// The latest `latest` lines of the log of the wall `by` serves, the newest first, in a database transaction held to that wall,
    /// each read back after its tag is checked under the wall's key (design.md E4). It is the log's one read.
    ///
    /// # Errors
    /// The database library's refusal; the unit's refusal of a line it cannot read; `RowTagFailed` when a line's tag is not its row's.
    pub async fn request_log(&self, by: &Writer, latest: u64) -> Result<Vec<RequestLine<Read>>, Refusal> {
        let wall = by.wall();
        let select = Prepared::select(
            &Query::select()
                .columns(RequestLine::<Read>::columns())
                .from(RequestColumn::Table)
                .and_where(store::wall::holds(wall, RequestColumn::Wall))
                .order_by(RequestColumn::At, Order::Desc)
                .order_by(RequestColumn::Request, Order::Desc)
                .order_by(RequestColumn::KeyId, Order::Desc)
                .limit(latest)
                .to_owned(),
        )?;
        self.select_open::<RequestLine<Read>>(wall, select).await
    }
}
