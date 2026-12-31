//! The read of every wall's two chains for the sealer.

use crate::refusal::Refusal;
use crate::refusal_units::RefusalLog;
use crate::sealing::Blocks;
use crate::walls::door::Walls;
use crate::walls::logged::Logged;
use base::id::Uuid;
use seal::verify::Chain;

/// Which of a wall's two chains is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Of {
    /// Its blocks, one for each commit.
    Blocks,
    /// Its log of refusal units.
    Refusals,
}

impl Walls {
    /// The blocks of every wall the record holds, each wall's as the store holds them, unchecked: the log the separate sealer reads
    /// (design.md E5). No writer is started and nothing is written: each wall is read in one database transaction that is rolled
    /// back, so the sealer process, which is not the wall's writer, reads the chain of a wall the front writes. A wall whose blocks
    /// cannot be read is named with its refusal, and the others are read.
    ///
    /// # Errors
    /// As `reopen_all`.
    pub async fn stored_chains(&self) -> Result<Vec<Logged>, Refusal> {
        self.every(&Of::Blocks).await
    }

    /// The log of refusal units of every wall the record holds, read as `stored_chains` reads the walls' blocks: what the sealer signs
    /// beside them, each chain under its log's own id (`seal::refusal_log`), named here by its wall.
    ///
    /// # Errors
    /// As `reopen_all`.
    pub async fn stored_refusal_logs(&self) -> Result<Vec<Logged>, Refusal> {
        self.every(&Of::Refusals).await
    }

    /// The chain `of` every wall the record holds, or the refusal of its read.
    async fn every(&self, of: &Of) -> Result<Vec<Logged>, Refusal> {
        let mut logged = Vec::new();
        for (wall, held) in self.founded_walls().await? {
            let chain = match held {
                Ok(()) => self.chain_of(wall, of).await,
                Err(refused) => Err(refused),
            };
            logged.push(Logged { wall, chain });
        }
        Ok(logged)
    }

    /// The chain `of` `wall` as the store holds it, read in one database transaction that is rolled back.
    async fn chain_of(&self, wall: Uuid, of: &Of) -> Result<Chain, Refusal> {
        let mut work = self.begin_of(wall).await?;
        let read = match of {
            Of::Blocks => Blocks::read(&mut work).await.map(Blocks::into_chain),
            Of::Refusals => work.refusal_log().await.map(RefusalLog::into_chain),
        };
        work.ended(read).await
    }
}
