//! The route that reads a unit's versions.

use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::answer::VersionsAnswer;
use contract::refusal::Refusal;
use contract::wire::Read as SignedRead;
use engine::opening::{Reader, Revealed, SealedRow};
use engine::read::Read;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use serde_json::json;
use store::stored::Cell;

impl Front {
    /// `GET /v1/walls/{wall}/units/{unit}/versions`: every version the unit has had, each with its transaction, its time and the facts
    /// that transaction stated of the unit, read from the unit's start row, its version rows and its fact rows.
    pub(crate) async fn unit_versions(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let scope = self.proven(&opened, read.received(), &action::operation::Operation::Read).await?.scope(vec![read.target()]).await?;
        let walls = self.walls(&opened.environment);
        let started = Read::<Start<Marked>>::of()?.equals(store::record::start::StartColumn::Unit, Cell::Id(read.target()));
        let starts: Vec<Start<Marked>> = walls.select(&opened.writer, &started).await?;
        let start = starts.first().ok_or(Refusal::UnitUnknown)?;
        let made = Read::<VersionRow<Marked>>::of()?.equals(store::record::state::VersionColumn::Unit, Cell::Id(read.target()));
        let versions: Vec<VersionRow<Marked>> = walls.select(&opened.writer, &made).await?;
        let of_unit = Read::<FactRow<Marked>>::of()?.equals(store::record::fact::FactColumn::Unit, Cell::Id(read.target()));
        // The facts the agent's read grant does not cover are not returned: each version keeps only the covered ones.
        let facts: Vec<FactRow<Marked>> = walls.select(&opened.writer, &of_unit).await?.into_iter().filter(|row| scope.reads(row.attribute(), read.target())).collect();
        let labels = self.labels(&opened).await?;
        // The service role, the developer's secret key, is shown each sensitive value opened; every other reader the sealed bytes.
        let revealed = match walls.reader(&opened.writer, read.received(), crate::now_micros()?).await? {
            Reader::Service(role) => opened.writer.reveal(&role, read.target(), facts.iter().map(SealedRow::of).collect()).await?,
            Reader::Ungranted => Revealed::nothing(wall),
        };
        Ok(Reply::ok(json!(VersionsAnswer::opened(start, &versions, &facts, &labels, &revealed)?)))
    }
}
