//! The whole verification of a wall's seal.

use super::blocks::Blocks;
use super::observation::Observation;
use super::rows::Rows;
use crate::refusal::Refusal;
use crate::store::Work;
use seal::publish::Publication;
use seal::verify::Finding;
use seal::verify::Report;
use std::collections::BTreeSet;

impl Work {
    /// Verify the seal of this transaction's wall: every block stored and every row of the wall, against what the wall has published
    /// (`Walls::verify`, which opens the transaction). The transaction is ended once the rows are read, before they are compared.
    ///
    /// # Errors
    /// The database's refusal, the seal's refusal of a stored block, or the seal's refusal of the comparison.
    pub(crate) async fn verify(mut self, publication: &Publication) -> Result<Report<Refusal>, Refusal> {
        let blocks = Blocks::read(&mut self).await?;
        let rows = Rows::read(&mut self, &blocks).await?;
        let wall = self.wall();
        self.rollback().await?;
        let Observation { observed, unsealed, made } = rows.observed(&blocks)?;
        let walked = rows.walked(&blocks);
        let mut more: BTreeSet<Finding<Refusal>> = rows.runs(wall, &walked)?;
        more.extend(rows.paths(&blocks, &made)?);
        more.extend(rows.orphans());
        more.extend(rows.repeats_unsealed(&blocks));
        more.extend(blocks.unreadable.iter().map(|sequence| Finding::<Refusal>::BlockChanged { sequence: *sequence }));
        Ok(blocks.chain.verify(&observed, &unsealed, publication)?.with(more.into_iter().collect()))
    }
}
