//! Red team (ADR 0004; plan.md step 4; docs/design.md section 6, "The act ceiling"; docs/design/core-rules.md bar 6). One act
//! holds at most 200 paths, 500 facts, 200 memberships and 500 starts, and an act over any one is refused with its own code. This
//! attacks the edge: exactly every ceiling is taken, one past any one is refused with that ceiling's code, and an act over more
//! than one is refused with the first of the four, so a caller cannot learn the second by lifting the first.

use transaction::ceiling::{FACTS, MEMBERSHIPS, PATHS, STARTS, Within};
use transaction::refusal::Refusal;

/// One past `ceiling`, or a string when usize cannot hold it (it always can here, so a failure is named).
fn past(ceiling: usize) -> Result<usize, String> {
    ceiling.checked_add(1).ok_or_else(|| format!("the ceiling {ceiling} is the most usize"))
}

#[test]
fn redteam_an_act_at_every_ceiling_is_taken_and_one_over_any_one_is_refused_with_its_code() -> Result<(), String> {
    if Within::of(PATHS, FACTS, MEMBERSHIPS, STARTS).is_err() {
        return Err(format!("an act at every ceiling ({PATHS} paths, {FACTS} facts, {MEMBERSHIPS} memberships, {STARTS} starts) was refused"));
    }
    match Within::of(past(PATHS)?, FACTS, MEMBERSHIPS, STARTS) {
        Err(Refusal::PathsOverCeiling) => {}
        other => return Err(format!("one path past the ceiling gave {other:?}, not PathsOverCeiling")),
    }
    match Within::of(PATHS, past(FACTS)?, MEMBERSHIPS, STARTS) {
        Err(Refusal::FactsOverCeiling) => {}
        other => return Err(format!("one fact past the ceiling gave {other:?}, not FactsOverCeiling")),
    }
    match Within::of(PATHS, FACTS, past(MEMBERSHIPS)?, STARTS) {
        Err(Refusal::MembershipsOverCeiling) => {}
        other => return Err(format!("one membership past the ceiling gave {other:?}, not MembershipsOverCeiling")),
    }
    match Within::of(PATHS, FACTS, MEMBERSHIPS, past(STARTS)?) {
        Err(Refusal::StartsOverCeiling) => {}
        other => return Err(format!("one start past the ceiling gave {other:?}, not StartsOverCeiling")),
    }
    Ok(())
}

#[test]
fn redteam_an_act_over_more_than_one_ceiling_is_refused_with_the_first_of_the_four() -> Result<(), String> {
    match Within::of(past(PATHS)?, past(FACTS)?, past(MEMBERSHIPS)?, past(STARTS)?) {
        Err(Refusal::PathsOverCeiling) => Ok(()),
        other => Err(format!("an act over every ceiling gave {other:?}, not PathsOverCeiling, the first of the four")),
    }
}
