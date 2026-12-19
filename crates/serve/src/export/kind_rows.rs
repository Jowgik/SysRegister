//! One kind's units in an export.

use super::chain::Chain;

/// One kind's units, each with its chain.
#[derive(Debug)]
pub struct KindRows {
    pub(super) kind: String,
    pub(super) chains: Vec<Chain>,
}
