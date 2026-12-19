//! The route that replays a wall's record.

use crate::difference::shown_difference;
use crate::front::Front;
use crate::replay_url::replay_url;
use crate::replica::Replica;
use crate::reply::Reply;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::Read as SignedRead;
use serde_json::{Value, json};

impl Front {
    /// `GET /v1/walls/{wall}/replay` (bar 2): every stored act of the wall run again, in sequence, on a fresh database of the sandbox
    /// server under the same wall keys (`engine::recorded::Record::check`), and each difference from what is stored named. The
    /// database is dropped after.
    pub(crate) async fn replay(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, read.received()).await?.scope(Vec::new()).await?;
        let record = engine::recorded::Record::read(self.walls(&opened.environment), &opened.writer).await?;
        let replay = id::issue();
        let url = replay_url(&self.sandbox_url, replay)?;
        Replica::Made.at(url.clone()).await?;
        let checked = self.rerun(&url, replay, record).await;
        Replica::Gone.at(url).await?;
        let (acts, findings) = checked?;
        let shown: Vec<Value> = findings.iter().map(|finding| json!({"act": finding.act().to_string(), "sequence": finding.sequence(), "difference": shown_difference(finding.difference())})).collect();
        Ok(Reply::ok(json!({"wall": wall.to_string(), "acts": acts, "findings": shown})))
    }
}
