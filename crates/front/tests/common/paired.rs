//! A wall founded in a project of its own, for the harnesses whose tests each want one business wall: a project wall is founded and its
//! chain signed by the sealer this test is, then the wall is founded under it carrying the project's sealed act (design.md 4.7). It stands on
//! `posted.rs` and `sealed.rs`.

use super::common::{Founded, Placing, Project};
use super::posted::found;
use super::sealed::{Front, declaring_of};
use base::id::Uuid;
use contract::wire::Environment;
use serde_json::Value;
use support::failure::Failure;

/// A project wall founded in the live database, and a wall founded in `environment` under it: the wall and the front's answer to its
/// founding. The Agent kind of both states its state by `state`.
///
/// # Errors
/// As `found` and `declaring_of`.
pub(crate) fn found_in_a_project(front: &impl Front, environment: &Environment, state: Uuid) -> Result<(Founded, Value), Failure> {
    let (project, _answered) = found(front, &Environment::Live, state, &Placing::Itself)?;
    let declaring = declaring_of(front, Environment::Live, &project.place, &project.secret)?;
    found(front, environment, state, &Placing::Under(&Project::of(project.place.wall(), declaring)))
}
