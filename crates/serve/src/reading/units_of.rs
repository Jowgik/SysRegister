//! The route that reads the units of a kind.

use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::answer::UnitsAnswer;
use contract::refusal::Refusal;
use contract::wire::KindRead;
use engine::kind_rules::kinds::HeldKind;
use engine::read::Read;
use record::start::Start;
use serde_json::json;
use store::stored::Cell;

impl Front {
    /// `GET /v1/walls/{wall}/units?kind={name}`: the units realized under the kind, each with the kind and the version it is pinned to,
    /// read from the units' start rows by the kind's name.
    pub(crate) async fn units_of(&self, wall: Uuid, asked: KindRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, asked.read().received(), &action::operation::Operation::Read).await?;
        let carriages = self.carriages(&opened).await?;
        if !carriages.names().contains(asked.kind()) {
            return Err(Refusal::KindUnknown);
        }
        let version = carriages.in_force(wall)?.in_force(asked.kind()).ok_or(Refusal::KindUnknown)?.version();
        let held = Read::<Start<Marked>>::of()?.equals(store::record::start::StartColumn::Kind, Cell::Text(String::from(asked.kind())));
        let stored: Vec<Start<Marked>> = self.walls(&opened.environment).select(&opened.writer, &held).await?;
        // Each listed unit is held to the read grant's reach: a unit the grant does not reach is not listed.
        let reached = reader.scope(stored.iter().map(Start::unit).collect()).await?;
        let starts: Vec<Start<Marked>> = stored.into_iter().filter(|start| reached.reaches(start.unit())).collect();
        let acts: Vec<Uuid> = starts.iter().map(Start::tx).collect();
        let times = self.walls(&opened.environment).transaction_times(&opened.writer, &acts).await?;
        Ok(Reply::ok(json!(UnitsAnswer::of(asked.kind(), version, &starts, &times)?)))
    }
}
