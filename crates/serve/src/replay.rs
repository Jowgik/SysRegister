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
    /// server under the same wall keys (`engine::recorded::Record::check`), and each difference from what is stored named, with each kept
    /// ID token that does not hold again under its issuer's key (`tokens_rechecked`), in the wall's sequence. The database is dropped after.
    pub(crate) async fn replay(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, read.received(), &action::operation::Operation::Read).await?.scope(Vec::new()).await?;
        let record = engine::recorded::Record::read(self.walls(&opened.environment), &opened.writer).await?;
        let tokens = self.tokens_rechecked(&opened, &record).await?;
        let replay = id::issue();
        let url = replay_url(&self.sandbox_url, replay)?;
        Replica::Made.at(url.clone()).await?;
        let checked = self.rerun(&url, replay, record).await;
        Replica::Gone.at(url).await?;
        let (acts, findings) = checked?;
        let mut placed: Vec<(i64, Value)> =
            findings.iter().map(|finding| (finding.sequence(), json!({"act": finding.act().to_string(), "sequence": finding.sequence(), "difference": shown_difference(finding.difference())}))).collect();
        placed.extend(tokens.iter().map(|finding| (finding.sequence(), finding.shown())));
        placed.sort_by_key(|(sequence, _shown)| *sequence);
        let shown: Vec<Value> = placed.into_iter().map(|(_sequence, shown)| shown).collect();
        Ok(Reply::ok(json!({"wall": wall.to_string(), "acts": acts, "findings": shown})))
    }
}
