//! A record checked on the database of its replay.

use crate::front::Front;
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::logins::Closed;
use engine::walls::Walls;
use std::sync::Arc;

/// The most connections the front holds to the database of one replay.
pub const REPLAY_POOL: u32 = base::limits::REPLAY_CONNECTIONS;

impl Front {
    /// The record checked on the database of `replay` at `url`, which is first closed to every other login, on a blocking task of its own:
    /// the engine's check is a future a connection's task cannot hold across its awaits (it is not `Send` for every lifetime), so it runs
    /// to its end there.
    pub(crate) async fn rerun(&self, url: &str, replay: Uuid, record: engine::recorded::Record) -> Result<(usize, Vec<engine::recorded::Finding>), Refusal> {
        let (url, keys, anchor, handle) = (url.to_owned(), Arc::clone(&self.keys), self.anchor.of_replay(), tokio::runtime::Handle::current());
        let task = tokio::task::spawn_blocking(move || {
            handle.block_on(async move {
                engine::logins::close(&url, Closed::Replay { replay }).await?;
                let rerun = Walls::connect(&url, REPLAY_POOL, keys, anchor).await?;
                rerun.migrate().await?;
                let findings = record.check(&rerun).await?;
                Ok::<_, engine::refusal::Refusal>((record.acts().len(), findings))
            })
        });
        match task.await {
            Ok(checked) => Ok(checked?),
            Err(_task) => Err(Refusal::ReplayUnmade),
        }
    }
}
