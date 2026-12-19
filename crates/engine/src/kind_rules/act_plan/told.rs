//! Holds what the writer's memory tells of one unit the act starts or changes.

use base::id::Uuid;
use operators::rule::{Balance, Earlier};
use std::collections::BTreeSet;

/// What the writer's memory holds of one unit the act starts or changes, for the rules that read who acts and what a unit holds: the
/// attributes the act states, who asserted each fact the unit held before the act, and what the unit holds in each measure its kind
/// declares as the act leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    pub(super) stated: BTreeSet<Uuid>,
    pub(super) earlier: Vec<Earlier>,
    pub(super) balances: Vec<Balance>,
}
