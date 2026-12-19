//! The verifying of the chain alone.

use super::chain::Chain;
use super::compared::Compared;
use super::finding::Finding;
use super::intact::Intact;
use super::report::Report;
use super::verdict::Verdict;
use super::walked::Walked;
use crate::block::Stored;
use crate::publish::Publication;
use crate::refusal::Refusal;
use std::convert::Infallible;

impl Chain {
    /// The chain alone: the blocks as stored, in the order stored, against the wall and the last published head. Names a
    /// block changed, removed or missing from the end and a gap in the numbers; compares no rows.
    ///
    /// # Errors
    /// `OfAnotherWall` when `publication` is of another wall; the abstract unit's refusal from a hash.
    pub fn verify_chain(&self, publication: &Publication) -> Result<Report<Infallible>, Refusal> {
        let Walked { findings, changed: _, last: _ } = self.walk(publication)?;
        Ok(Report { blocks: self.blocks.len(), commits: Compared::ChainOnly, findings: Finding::ordered(findings) })
    }

    /// The chain alone, as a verdict: when nothing is found, the chain as the verified type a writer resumes from, its blocks
    /// moved, not copied.
    ///
    /// # Errors
    /// As `verify_chain`.
    pub fn intact(self, publication: &Publication) -> Result<Verdict, Refusal> {
        let report = self.verify_chain(publication)?;
        match report.findings.first() {
            None => Ok(Verdict::Intact(Intact { wall: self.wall, blocks: self.blocks.into_iter().map(Stored::sealed).map(|block| (block.sequence(), block)).collect() })),
            Some(_first) => Ok(Verdict::Tampered(report)),
        }
    }
}
