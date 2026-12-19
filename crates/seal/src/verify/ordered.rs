//! The one order of findings.

use super::finding::Finding;

impl<R: Ord> Finding<R> {
    /// Findings by the commit number they start at, then those with none, ties by the findings' own order.
    pub(super) fn ordered(mut findings: Vec<Self>) -> Vec<Self> {
        findings.sort_by(|left, right| {
            left.at().cmp(&right.at()).then_with(|| left.cmp(right))
        });
        findings
    }
}
