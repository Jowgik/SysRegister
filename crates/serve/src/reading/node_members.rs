//! The route that reads a node's members.

use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::answer::MembersAnswer;
use contract::refusal::Refusal;
use contract::wire::Read as SignedRead;
use engine::cause::Cause;
use engine::read::Read;
use serde_json::json;
use std::collections::BTreeMap;
use store::stored::Cell;
use transaction::Header;

impl Front {
    /// `GET /v1/walls/{wall}/nodes/{node}/members`: the node's members, each with every row that joined or left it, and the time of
    /// the transaction that made the row, read from the node's own row and its membership rows.
    pub(crate) async fn node_members(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, read.received(), &action::operation::Operation::Read).await?;
        let walls = self.walls(&opened.environment);
        let named = Read::<node::Header<Marked>>::of()?.equals(store::node::Column::Id, Cell::Id(read.target()));
        let headers: Vec<node::Header<Marked>> = walls.select(&opened.writer, &named).await?;
        let header = headers.first().ok_or(Refusal::NodeUnknown)?;
        let held = Read::<node::change::Change<Marked>>::of()?.equals(store::node::change::Column::Node, Cell::Id(read.target()));
        let stored: Vec<node::change::Change<Marked>> = walls.select(&opened.writer, &held).await?;
        // Each listed member is held to the read grant's reach: a member the grant does not reach is not listed.
        let reached = reader.scope(stored.iter().map(|change| change.member().id()).collect()).await?;
        let changes: Vec<node::change::Change<Marked>> = stored.into_iter().filter(|change| reached.reaches(change.member().id())).collect();
        let made = Read::<Header<Cause, Marked>>::of()?.among(store::transaction::Column::Id, changes.iter().map(|change| Cell::Id(change.transaction())).collect());
        let transactions: Vec<Header<Cause, Marked>> = walls.select(&opened.writer, &made).await?;
        let times: BTreeMap<Uuid, i64> = transactions.iter().map(|transaction| (transaction.id(), transaction.time())).collect();
        let answer = MembersAnswer::of(read.target(), header.under().name(), header.under().version(), &changes, &times)?;
        Ok(Reply::ok(json!(answer)))
    }
}
