//! The route of a graph read (ADR 0019).

pub mod walk;

use crate::route::{Sent, body};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::graph::{GraphAnswer, Tree};
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;
use walk::Walk;

impl Front {
    /// `POST /v1/walls/{wall}/graph`: one query tree over the wall, answered at one head of it. The tree is parsed and held to the read
    /// ceiling before the proof is read, held to the wall's kinds in force from the writer's memory after it, and only then is any row
    /// read: every hop at one head (`Walls::head`), every listed row and every fact held to the reader's read grant (`Reader::scope`),
    /// each sensitive value shown as the read of its kind of answer shows it today.
    ///
    /// # Errors
    /// The tree's refusals (`BodyNotJson`, `GraphHopUndeclared`, `GraphOverCeiling`, `QueryLimitOutside`); the proof's; the kinds'
    /// (`GraphKindUndeclared`, `GraphFactUndeclared`, `GraphHopUndeclared`); `UnitUnknown` and `NodeUnknown` for a root the wall does
    /// not hold of the kind named; the node unit's `NotGranted` for a root the grant does not reach; the reads' refusals.
    pub(crate) async fn graph(&self, wall: Uuid, received: &Received, body: &Sent<body::Graph>) -> Result<Reply, Refusal> {
        let bounded = Tree::of(body.read()?)?.bounded()?;
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, received, &action::operation::Operation::Read).await?;
        let kinds = opened.writer.kinds().await?;
        let declared = bounded.declared(|name| kinds.in_force(name))?;
        let walls = self.walls(&opened.environment);
        let labels = self.labels(&opened).await?;
        let shown = walls.reader(&opened.writer, received, crate::now_micros()?).await?;
        let mut head = walls.head(&opened.writer).await?;
        let taken = Walk { reader: &reader, writer: &opened.writer, labels: &labels, shown: &shown };
        let walked = taken.root(&mut head, declared.tree()).await;
        head.end().await?;
        Ok(Reply::ok(json!(GraphAnswer::of(walked?, declared.rows()))))
    }
}
