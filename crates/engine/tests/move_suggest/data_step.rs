//! A move that carries a data step: acts on the wall's own units, judged and written with the move as one whole act (founder,
//! 2026-11-27: "right. ok. this version makes sense. but refusal without suggestion is worthless", answering whether a migration may
//! carry a data step). The whole is applied, or the whole is refused with the suggestions for every unit still breaking.

use crate::{MOVE, Stuck, sold_breaks, stuck};
use base::fact::FactValue;
use base::id::Uuid;
use engine::command::{Changing, Command, FactAsk};
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::suggest::Suggestion;
use fixture::lane::{start_rows, versions_of};
use fixture::outcome::{applied, is_applied, refused, said, was_applied};
use record::fact::Stance;
use support::failure::Failure;
use support::project::{engine_on, run};

/// The change of `unit` to the state `to`.
fn to(held: &Stuck, unit: Uuid, to: &str) -> Result<Changing, Failure> {
    Ok(Changing::new(unit).stating(FactAsk::new(held.world.state, FactValue::text(to)?, Stance::Assert)))
}

/// The move to version 2 with a data step that brings each unit of `fixed` out of sold into open.
fn moving_with(held: &Stuck, fixed: &[Uuid]) -> Result<Command, Failure> {
    let mut command = held.world.carries(&held.second)?;
    for unit in fixed {
        command = command.changing(to(held, *unit, "open")?);
    }
    Ok(command)
}

#[test]
fn atomic_a_data_step_that_fixes_every_unit_is_applied_with_the_move_as_one_transaction() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let done = applied(held.writer.apply(moving_with(&held, &held.sold)?).await, "the move with a data step that fixes both units")?;
        let of_the_act = done.versions().iter().filter(|row| held.sold.contains(&row.unit())).filter(|row| row.tx() == done.transaction()).count();
        let first = versions_of(&walls, &held.writer, held.sold[0]).await?;
        let second = versions_of(&walls, &held.writer, held.sold[1]).await?;
        let in_two = held.writer.apply(held.world.command("starts a listing")?.starting(held.world.listed(&held.second)?)).await;
        support::say!("atomic: the move applied as {}; versions of the two units: {first:?} {second:?}; both written by the move's transaction: {of_the_act}; a start under version 2: {}", done.transaction(), said(&in_two));
        if of_the_act == 2 && first == [1, 2, 3] && second == [1, 2, 3] && is_applied(&in_two) { Ok(()) } else { Err(Failure::unequal("the rows of the act's transaction, the versions of the two units, and a start under version 2", &(2_usize, [1_i32, 2_i32, 3_i32], [1_i32, 2_i32, 3_i32], "Applied"), &(of_the_act, &first, &second, &in_two))) }
    })
}

#[test]
fn atomic_a_data_step_that_misses_one_unit_refuses_the_whole_act_with_that_unit_suggested_and_writes_nothing() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let before = (versions_of(&walls, &held.writer, held.sold[0]).await?, versions_of(&walls, &held.writer, held.sold[1]).await?, format!("{:?}", start_rows(&walls, &held.writer).await?));
        let done = refused(held.writer.apply(moving_with(&held, &held.sold[..1])?).await, &MOVE, "the move with a data step that fixes one of two units")?;
        let after = (versions_of(&walls, &held.writer, held.sold[0]).await?, versions_of(&walls, &held.writer, held.sold[1]).await?, format!("{:?}", start_rows(&walls, &held.writer).await?));
        let in_two = held.writer.apply(held.world.command("starts a listing")?.starting(held.world.listed(&held.second)?)).await;
        let suggested: Vec<(Uuid, engine::kind_rules::suggest::Breaks)> = done.suggestions().iter().map(|suggestion| (suggestion.unit(), suggestion.breaks().clone())).collect();
        let want = vec![(held.sold[1], sold_breaks(held.world.state))];
        support::say!("atomic: refused, naming {:?}", done.suggestions().iter().map(Suggestion::says).collect::<Vec<String>>());
        if suggested == want && before == after && before.0 == [1, 2] && before.1 == [1, 2] && matches!(&in_two, Ok(engine::outcome::Outcome::Refused(refusal)) if refusal.cause() == Cause::Kind(Rule::UnitOfNoKindInForce)) {
            Ok(())
        } else {
            Err(Failure::unequal("the suggestions, the versions 1 and 2 of each unit and the start rows after, and a start under version 2", &(&want, &before, Cause::Kind(Rule::UnitOfNoKindInForce)), &(&suggested, &after, &in_two)))
        }
    })
}

#[test]
fn enforced_a_data_step_that_puts_a_unit_into_a_dropped_state_refuses_the_whole_act() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let command = moving_with(&held, &held.sold)?.changing(to(&held, held.open, "sold")?);
        let done = refused(held.writer.apply(command).await, &MOVE, "the move whose data step moves a unit into sold")?;
        let units: Vec<Uuid> = done.suggestions().iter().map(Suggestion::unit).collect();
        if units == [held.open] { Ok(()) } else { Err(Failure::unequal("the units suggested for, the one put into sold alone", &[held.open], &units)) }
    })
}

#[test]
fn compatible_a_move_with_no_data_step_is_judged_as_before() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let done = refused(held.writer.apply(held.world.carries(&held.second)?).await, &MOVE, "the move with no data step")?;
        let mut other_world = support::project::World::new();
        let (other, first, second) = crate::founded(&walls, &mut other_world).await?;
        let _open = crate::started_in(&other, &other_world, &first, "open").await?;
        let moved = other.apply(other_world.carries(&second)?).await;
        was_applied(&moved, "the move beside a unit in open")?;
        if done.blockers() == held.sold { Ok(()) } else { Err(Failure::unequal("the blockers of the move with no data step", &held.sold, &done.blockers())) }
    })
}
