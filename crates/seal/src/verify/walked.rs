//! What walking the chain gives.

use super::finding::Finding;
use crate::tip::Last;
use std::collections::BTreeSet;

/// What walking the chain gives: its findings, the numbers named changed, and where the chain was found to end.
#[derive(Debug)]
pub struct Walked<R> {
    pub(super) findings: Vec<Finding<R>>,
    pub(super) changed: BTreeSet<i64>,
    pub(super) last: Last,
}
