//! The one detector of a stored nesting loop gives up the error of a walk it could not finish, never the nodes found so far. Read in the
//! crate (`crates/node/src/lib.rs`), since the detector is private to it.

use crate::change::{Change, Numbered, Step};
use crate::member::Member;
use crate::refusal::Refusal;
use crate::roster::Roster;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeSet;
use support::failure::{Failure, same};

const WALL: Uuid = Uuid::from_u128(1);
const LOW: Uuid = Uuid::from_u128(2);
const MIDDLE: Uuid = Uuid::from_u128(3);
const HIGH: Uuid = Uuid::from_u128(4);

/// `member` joined to `node`, as a stored row.
fn joined(node: Uuid, member: Uuid) -> Result<Change<Read>, Refusal> {
    Change::stored(WALL, Uuid::from_u128(9), 1, Numbered::of(Member::Node(member), node, Step::Join, 1, 1, 1), [0; 32])
}

/// The nodes on a loop among `candidates`, where `LOW` is inside `MIDDLE` and `MIDDLE` is inside `HIGH`: a walk from `LOW` is 2 levels.
fn loops_among(candidates: &[Uuid]) -> Result<BTreeSet<Uuid>, Refusal> {
    let roster = Roster::from_latest(WALL, &[joined(MIDDLE, LOW)?, joined(HIGH, MIDDLE)?])?;
    roster.loops(&candidates.iter().copied().collect())
}

#[test]
fn enforced_a_loop_walk_past_its_bound_is_refused_whole() -> Result<(), Failure> {
    same("a walk of 2 levels bounded at 1", &loops_among(&[LOW]), &Err(Refusal::WalkTooDeep))
}

#[test]
fn correct_a_loop_walk_over_every_node_is_never_too_deep() -> Result<(), Failure> {
    same("a tree with every node named", &loops_among(&[LOW, MIDDLE, HIGH]), &Ok(BTreeSet::new()))
}
