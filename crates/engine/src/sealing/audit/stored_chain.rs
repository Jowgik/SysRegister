//! A wall's stored chain, for the separate sealer.

use crate::refusal::Refusal;
use crate::sealing::Blocks;
use crate::walls::Walls;
use crate::writer::Writer;
use seal::verify::Chain;

impl Walls {
    /// The wall's blocks as the store holds them, unchecked: the log the separate sealer reads (design.md E5). The engine hands
    /// the sealer this value and holds no key and no head store to write.
    ///
    /// # Errors
    /// The database's refusal, or the seal's refusal of a stored block.
    pub async fn stored_chain(&self, by: &Writer) -> Result<Chain, Refusal> {
        let mut work = self.begin(by).await?;
        let blocks = Blocks::read(&mut work).await?;
        work.rollback().await?;
        Ok(blocks.chain)
    }
}
