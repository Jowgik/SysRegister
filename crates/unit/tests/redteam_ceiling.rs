//! Red team (ADR 0004; plan.md step 4; docs/design.md section 6, "The act ceiling"; docs/design/core-rules.md bar 6). One act
//! holds at most 200 paths, 500 facts, 200 memberships and 500 starts, and an act over any one is refused with its own code. This
//! attacks the edge: exactly every ceiling is taken, one past any one is refused with that ceiling's code, and an act over more
//! than one is refused with the first of the four, so a caller cannot learn the second by lifting the first.

use support::failure::Failure;
use transaction::ceiling::{FACTS, MEMBERSHIPS, PATHS, STARTS, Within};
use transaction::refusal::Refusal;

/// One past `ceiling`, or the failure of it when usize cannot hold it (it always can here, so a failure is named).
fn past(ceiling: usize) -> Result<usize, Failure> {
    ceiling.checked_add(1).ok_or_else(|| Failure::overflow("one past a ceiling"))
}

#[test]
fn redteam_an_act_at_every_ceiling_is_taken_and_one_over_any_one_is_refused_with_its_code() -> Result<(), Failure> {
    if let Err(refused) = Within::of(PATHS, FACTS, MEMBERSHIPS, STARTS) {
        return Err(Failure::from(refused).within("an act at every ceiling"));
    }
    match Within::of(past(PATHS)?, FACTS, MEMBERSHIPS, STARTS) {
        Err(Refusal::PathsOverCeiling) => {}
        other => return Err(Failure::unrefused(&Refusal::PathsOverCeiling, &other)),
    }
    match Within::of(PATHS, past(FACTS)?, MEMBERSHIPS, STARTS) {
        Err(Refusal::FactsOverCeiling) => {}
        other => return Err(Failure::unrefused(&Refusal::FactsOverCeiling, &other)),
    }
    match Within::of(PATHS, FACTS, past(MEMBERSHIPS)?, STARTS) {
        Err(Refusal::MembershipsOverCeiling) => {}
        other => return Err(Failure::unrefused(&Refusal::MembershipsOverCeiling, &other)),
    }
    match Within::of(PATHS, FACTS, MEMBERSHIPS, past(STARTS)?) {
        Err(Refusal::StartsOverCeiling) => {}
        other => return Err(Failure::unrefused(&Refusal::StartsOverCeiling, &other)),
    }
    Ok(())
}

#[test]
fn redteam_an_act_over_more_than_one_ceiling_is_refused_with_the_first_of_the_four() -> Result<(), Failure> {
    match Within::of(past(PATHS)?, past(FACTS)?, past(MEMBERSHIPS)?, past(STARTS)?) {
        Err(Refusal::PathsOverCeiling) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::PathsOverCeiling, &other).within("the first of the four")),
    }
}
