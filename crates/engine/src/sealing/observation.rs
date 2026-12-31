//! What the rows of a wall's blocks give the seal.

use super::recomputed::Recomputed;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::verify::Observed;
use std::collections::BTreeMap;

/// A version a commit made, as the seal remade it: the unit, the leaf its row stores, and what its rows recompute to.
#[derive(Debug)]
pub struct Remade {
    pub(super) unit: Uuid,
    pub(super) stored: [u8; 32],
    pub(super) recomputed: Recomputed,
}

/// What the rows of the wall's blocks give the seal: each commit's rows as its units recompute them, the transactions no
/// block seals, and each version a commit made, by its transaction. Its fields are read only by the seal and its audit, which
/// take it apart where it is made.
#[derive(Debug)]
pub struct Observation {
    pub(super) observed: Vec<Observed<Refusal>>,
    pub(super) unsealed: Vec<Uuid>,
    pub(super) made: BTreeMap<Uuid, Vec<Remade>>,
}
