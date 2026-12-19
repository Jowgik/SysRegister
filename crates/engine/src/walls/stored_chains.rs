//! The read of every wall's blocks for the sealer.

use crate::refusal::Refusal;
use crate::sealing::Blocks;
use crate::walls::door::Walls;
use crate::walls::logged::Logged;
use base::id::Uuid;
use seal::verify::Chain;

impl Walls {
    /// The blocks of every wall the record holds, each wall's as the store holds them, unchecked: the log the separate sealer reads
    /// (design.md E5). No writer is started and nothing is written: each wall is read in one database transaction that is rolled
    /// back, so the sealer process, which is not the wall's writer, reads the chain of a wall the front writes. A wall whose blocks
    /// cannot be read is named with its refusal, and the others are read.
    ///
    /// # Errors
    /// As `reopen_all`.
    pub async fn stored_chains(&self) -> Result<Vec<Logged>, Refusal> {
        let mut logged = Vec::new();
        for (wall, held) in self.founded_walls().await? {
            let chain = match held {
                Ok(()) => self.chain_of(wall).await,
                Err(refused) => Err(refused),
            };
            logged.push(Logged { wall, chain });
        }
        Ok(logged)
    }

    /// The blocks of `wall` as the store holds them, read in one database transaction that is rolled back.
    async fn chain_of(&self, wall: Uuid) -> Result<Chain, Refusal> {
        let mut work = self.begin_of(wall).await?;
        let blocks = Blocks::read(&mut work).await;
        work.ended(blocks.map(Blocks::into_chain)).await
    }
}
