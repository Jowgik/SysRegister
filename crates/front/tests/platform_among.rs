//! The one rule that names the platform wall among a live database's walls (`serve::platform::Among::of`, docs/defects.md row 89): the
//! front's start and the host's gate both read the platform by it. The earliest wall by id that states the operator's secret is the
//! platform; a wall that cannot be read before it, or with none stating it, makes the answer `Unreadable`. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

use base::id::Uuid;
use engine::walls::Holds;
use serve::platform::Among;
use std::collections::BTreeMap;
use std::fmt::Debug;
use support::failure::Failure;

#[track_caller]
fn same<T: Debug + PartialEq>(what: &'static str, got: &T, want: &T) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, want, got)) }
}

const FIRST: Uuid = Uuid::from_u128(1);
const SECOND: Uuid = Uuid::from_u128(2);
const THIRD: Uuid = Uuid::from_u128(3);

/// The walls as given, each with what it holds; the map orders them by id whatever order they are given in.
fn walls(given: Vec<(Uuid, Holds<&'static str>)>) -> BTreeMap<Uuid, Holds<&'static str>> {
    given.into_iter().collect()
}

#[test]
fn correct_a_database_with_no_wall_holds_no_platform() -> Result<(), Failure> {
    same("no wall", &Among::of(walls(Vec::new())), &Among::Absent)
}

#[test]
fn correct_walls_that_state_nothing_hold_no_platform() -> Result<(), Failure> {
    same("two silent walls", &Among::of(walls(vec![(FIRST, Holds::Silent), (SECOND, Holds::Silent)])), &Among::Absent)
}

#[test]
fn correct_the_earliest_wall_that_states_the_secret_is_the_platform() -> Result<(), Failure> {
    let given = vec![(THIRD, Holds::Stated("a customer's")), (SECOND, Holds::Stated("the platform's")), (FIRST, Holds::Silent)];
    same("the earliest that states it", &Among::of(walls(given)), &Among::Platform(SECOND, "the platform's"))
}

#[test]
fn correct_a_wall_that_cannot_be_read_after_the_platform_leaves_it_the_platform() -> Result<(), Failure> {
    let given = vec![(FIRST, Holds::Stated("the platform's")), (SECOND, Holds::Unreadable)];
    same("an unreadable wall after it", &Among::of(walls(given)), &Among::Platform(FIRST, "the platform's"))
}

#[test]
fn enforced_a_wall_that_cannot_be_read_before_the_earliest_stating_one_names_no_platform() -> Result<(), Failure> {
    let given = vec![(FIRST, Holds::Unreadable), (SECOND, Holds::Stated("a customer's, or the platform's"))];
    same("an unreadable wall before it", &Among::of(walls(given)), &Among::Unreadable)
}

#[test]
fn enforced_a_wall_that_cannot_be_read_with_none_stating_names_no_platform() -> Result<(), Failure> {
    let given = vec![(FIRST, Holds::Silent), (SECOND, Holds::Unreadable)];
    same("an unreadable wall and none stating", &Among::of(walls(given)), &Among::Unreadable)
}
