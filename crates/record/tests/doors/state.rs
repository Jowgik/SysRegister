//! The makers of a version's rows take the atom that owns the ids, never bare ids beside each other: each door below compiles only
//! for that signature. Read in the crate (`crates/record/src/state.rs`), since the makers are private to it.

use crate::fact::{FactRow, Statement};
use crate::start::Start;
use crate::state::{Change, VersionRow};
use base::id::Uuid;
use base::mark::Lent;

#[test]
fn enforced_a_fact_row_takes_its_wall_and_unit_from_the_start() {
    let _door: fn(&Start, Uuid, i64, &Statement) -> FactRow = FactRow::recorded::<Lent>;
}

#[test]
fn enforced_a_change_is_held_to_the_version_row_itself() {
    let _door: fn(&Change, &VersionRow) -> bool = Change::belongs_to::<Lent>;
}
