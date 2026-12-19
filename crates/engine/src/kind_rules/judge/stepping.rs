//! Says which kinds name the state steps of an act.

use crate::kind_rules::kinds::WallKinds;

/// Which kinds name the state steps of an act (`WallKinds::steps`).
#[derive(Debug)]
pub enum Stepping<'a> {
    /// The kinds the judge holds: the act's steps are named by them.
    Held,
    /// A move's data step: a step is named by the kinds the wall left or by the kinds it moves to.
    Between(&'a WallKinds),
}
