//! The holdings the paths of a wall make.

use base::id::Uuid;
use base::mark::Read;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeMap;

/// The holdings the paths make, by transaction and unit, and each transaction whose paths the record unit refuses.
#[derive(Debug)]
pub struct Derived {
    pub(super) holdings: BTreeMap<(Uuid, Uuid), Vec<record::value::HoldingRow<Read>>>,
    pub(super) refused: BTreeMap<Uuid, RecordRefusal>,
}
