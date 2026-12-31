//! Holds the units a wall's refused moves name to the wall's log of them.

use super::blocks::Blocks;
use super::rows::Rows;
use crate::cause::Cause;
use crate::outcome::Named;
use crate::refusal::Refusal;
use crate::refusal_units::RefusedMoves;
use crate::store::Work;
use seal::publish::Publication;
use seal::verify::Finding;
use std::collections::{BTreeMap, BTreeSet};

impl Rows {
    /// What the wall's log of refusal units finds wrong of the unit rows `work` reads, compared with `publication`, the last head signed of
    /// the log, each told of the commit of `blocks` that seals the refusal (`RefusalLog::findings`).
    ///
    /// # Errors
    /// The database's refusal; as `RefusalLog::findings`.
    pub(in crate::sealing) async fn refusals_proven(&self, work: &mut Work, blocks: &Blocks, publication: &Publication) -> Result<BTreeSet<Finding<Refusal>>, Refusal> {
        let mut moves = RefusedMoves { commits: BTreeMap::new(), naming: BTreeSet::new() };
        for header in &self.headers {
            if let Some(commit) = blocks.sealing(header.id()) {
                let _first = moves.commits.insert(header.id(), commit);
            }
            match header.outcome() {
                transaction::outcome::Outcome::<Cause>::Refused(cause) if Named::asked_of(&cause) => {
                    let _once = moves.naming.insert(header.id());
                }
                transaction::outcome::Outcome::<Cause>::Refused(_) | transaction::outcome::Outcome::<Cause>::Applied => {}
            }
        }
        let log = work.refusal_log().await?;
        let units = work.refusal_units().await?;
        log.findings(&units, &moves, publication)
    }
}
