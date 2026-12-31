//! The route that reads the nodes a unit is in.

use crate::page_asked::PageAsked;
use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::answer::{NodeStandingAnswer, UnitNodesAnswer};
use contract::refusal::Refusal;
use engine::read::Read;
use node::member::Member;
use record::start::Start;
use serde_json::json;
use std::collections::BTreeMap;
use store::stored::Cell;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/units/{unit}/nodes`: one page of the nodes the unit has joined or left, each by its last row for the unit, with
    /// the kind the node is realized under and that row's time: the reverse of a node's members (`node_members`).
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the reader's grant does not reach the unit; `UnitUnknown` when the wall holds no such unit; the
    /// page's refusals; the refusals of the reads.
    pub(crate) async fn unit_nodes(&self, wall: Uuid, unit: Uuid, received: &Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, received, &action::operation::Operation::Read).await?;
        let page = PageAsked::parse(query)?;
        if !reader.scope(vec![unit]).await?.reaches(unit) {
            return Err(Refusal::Node(node::refusal::Refusal::NotGranted));
        }
        let walls = self.walls(&opened.environment);
        let started = Read::<Start<Marked>>::of()?.equals(store::record::start::StartColumn::Unit, Cell::Id(unit));
        let starts: Vec<Start<Marked>> = walls.select(&opened.writer, &started).await?;
        if starts.is_empty() {
            return Err(Refusal::UnitUnknown);
        }
        let read = walls.member_of(&opened.writer, &Member::Record(unit), page.node()?, page.wanted()?).await?;
        let (last, next) = page.cut(read, |change| change.node().to_string());
        let mut nodes = Vec::with_capacity(last.len());
        if !last.is_empty() {
            let named = Read::<node::Header<Marked>>::of()?.among(store::node::Column::Id, last.iter().map(|change| Cell::Id(change.node())).collect());
            let stored: Vec<node::Header<Marked>> = walls.select(&opened.writer, &named).await?;
            let headers: BTreeMap<Uuid, node::Header<Marked>> = stored.into_iter().map(|header| (header.id(), header)).collect();
            let transactions: Vec<Uuid> = last.iter().map(node::change::Change::transaction).collect();
            let times = walls.transaction_times(&opened.writer, &transactions).await?;
            for change in &last {
                let header = headers.get(&change.node()).ok_or(Refusal::NodeUnknown)?;
                let time = *times.get(&change.transaction()).ok_or(Refusal::TransactionUnknown)?;
                nodes.push(NodeStandingAnswer::of(header, change, time));
            }
        }
        Ok(Reply::ok(json!(UnitNodesAnswer { unit: unit.to_string(), nodes, next })))
    }
}
