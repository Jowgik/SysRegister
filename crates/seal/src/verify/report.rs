//! What verifying reports.

use super::compared::Compared;
use super::finding::Finding;

/// What verifying checked and found. Ordered as its fields are, so a refusal that carries a report is ordered as every refusal is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Report<R> {
    pub(super) blocks: usize,
    pub(super) commits: Compared,
    pub(super) findings: Vec<Finding<R>>,
}

impl<R: Ord> Report<R> {
    /// How many stored blocks were checked.
    #[must_use]
    pub const fn blocks(&self) -> usize {
        self.blocks
    }

    /// Whether commits' rows were compared, and how many.
    #[must_use]
    pub fn commits(&self) -> Compared {
        self.commits.clone()
    }

    /// Every finding, by commit number, then the transactions no block names.
    #[must_use]
    pub fn findings(&self) -> &[Finding<R>] {
        &self.findings
    }

    /// The report with the findings the engine's own checks of the stored rows add (the memberships' runs, the wall's path),
    /// in the one order of findings.
    #[must_use]
    pub fn with(mut self, more: Vec<Finding<R>>) -> Self {
        self.findings.extend(more);
        self.findings = Finding::ordered(self.findings);
        self
    }

}
