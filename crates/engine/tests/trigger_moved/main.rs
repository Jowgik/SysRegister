//! A developer's trigger kind taken by a wall's move act, as every other kind is (founder, 2026-12-15: "Trigger: A"; design.md 4.7:
//! "Each wall takes a version by its own sealed move act"): the project declares the version, a definition only that fires nothing
//! there, and the wall that moves to it holds it among its trigger kinds (`Timed::moved_under`), judged there as a declaration is: its
//! automation agent, its call and its due attribute. On the scene of `trigger_kind` (`shared_core.rs`): a wall with its first agent and
//! its automation agent, orders in a pool the automation agent has authority over. Every check that reaches the writer runs against the
//! Postgres `DATABASE_URL` names. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../trigger_kind/shared_core.rs"]
mod shared;

use support::CausedBy as _;
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::Declare;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::refusal::Rule;
use engine::recorded::Record;
use engine::timed::refusal::Refusal as TimedRefusal;
use engine::writer::{Clock, Writer};
use fixture::image::triggers;
use fixture::outcome::{applied, refused};
use fixture::shared::{FAR, SECOND, order, plus};
use shared::{founded_as, ok, run, shop, stocked, Automated, Lane, World, STAMP};
use support::failure::Failure;
use unit::shelf::{Shelf, Version};
use unit::triggers::{Origin, Trigger};

/// The trigger kind "lapse" as the project numbers it: fires at the time each order states as when it lapses, calling the stamp
/// operation at `version`.
fn lapse(world: &World, version: i64) -> Result<Version<Trigger>, Failure> {
    let body = world.expiring("lapse", STAMP, version)?.body().clone();
    Ok(Shelf::<Trigger>::of(world.project).declared("lapse", body)?.1)
}

/// A wall that grants its automation agent State and holds one order that lapses one second after the writer's time now, no trigger
/// kind declared or moved to: the lane, the world, the writer and the order.
async fn lapsing() -> Result<(Lane, World, Writer, Uuid), Failure> {
    let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
    let orders = stocked(&world, &writer, &pool, 1).await?;
    let unit = order(&orders, 0)?;
    let now = applied(writer.apply(world.lapses(unit, FAR)?).await, "an order states a time far away")?.time();
    ok(writer.apply(world.lapses(unit, plus(now, SECOND)?)?).await, "the order states when it lapses")?;
    Ok((lane, world, writer, unit))
}

/// Wait until the wall's record holds at least one firing (at most thirty seconds): the writer looks at its own clock every tenth of
/// a second, so no check asks for the acts, it reads the record. The firings' kind names and versions.
async fn fired_once(lane: &Lane, writer: &Writer) -> Result<Vec<(String, i64)>, Failure> {
    for _each in 0_i32..300_i32 {
        let caused: Vec<(String, i64)> = triggers(&lane.walls, writer).await?.iter().filter_map(|row| row.caused_by().map(|by| (String::from(by.kind()), by.version()))).collect();
        if !caused.is_empty() {
            return Ok(caused);
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(Failure::missing("a firing", "the wall's record after thirty seconds"))
}

#[test]
fn correct_a_trigger_kind_version_is_carried_by_both_acts_and_only_a_move_puts_it_among_the_wall_s_trigger_kinds() -> Result<(), Failure> {
    let project = id::issue();
    let version = Shelf::<Trigger>::of(project).declared("signed", Trigger::new(Origin::Signed))?.1;
    let declared = Carried::declared(project, &version, &[])?;
    let moved = Carried::moved_own(project, &version, &[])?;
    match (declared.moved_trigger(), moved.moved_trigger()) {
        (None, Some(taken)) if *taken == version => Ok(()),
        other => Err(Failure::unequal("the trigger kind the declaration takes, and the one the move takes", &("none", &version), &other)),
    }
}

#[test]
fn correct_a_wall_moved_to_a_scheduled_trigger_kind_fires_it_for_its_due_order() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, _unit) = lapsing().await?;
        let moving = world.moves_by(&lapse(&world, 1)?, &world.covers()?, "moves to a trigger kind").await?;
        ok(writer.apply(moving).await, "the wall moves to the trigger kind the project declared")?;
        let caused = fired_once(&lane, &writer).await?;
        if caused.iter().all(|(kind, version)| kind == "lapse" && *version == 1) { Ok(()) } else { Err(Failure::unequal("the kind and version of every firing", &("lapse", 1_i32), &caused)) }
    })
}

/// The retired door (founder, 2026-12-17: "I don't see any reason to keep old door"): an act that declares a trigger kind by its own
/// declaration (`Declare::Kind`) is refused JG1451 and recorded, and the record of that refusal beside a kind the wall moved to, with
/// its firings, replays to the same rows.
#[test]
fn deterministic_an_act_through_the_retired_door_is_refused_jg1451_and_the_record_replays_to_the_same_rows() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, _unit) = lapsing().await?;
        let _refused = refused(writer.apply(world.declaring("declares a kind by its own act")?.declaring(Declare::Kind(world.expiring("held", STAMP, 1)?))).await, &Cause::Kind(Rule::Firing(TimedRefusal::DeclaringDoorRetired)), "the retired door")?;
        // The move by the scene's one door, `declares`: the project declares "lapse" at its first version and the wall moves to it.
        ok(writer.apply(world.declares(world.expiring("lapse", STAMP, 1)?).await?).await, "the wall moves to the trigger kind the project declared")?;
        let _caused = fired_once(&lane, &writer).await?;
        let record = Record::read(&lane.walls, &writer).await?;
        let other: Lane = lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::unequal("what the replay names as differing from the record", &"nothing", &found)) }
    })
}

#[test]
fn enforced_a_move_to_a_caused_trigger_kind_on_a_wall_with_no_automation_agent_is_refused_jg1411() -> Result<(), Failure> {
    run(async {
        let (_lane, world, writer) = founded_as(Clock::Hand, Automated::Absent).await?;
        // The project declares the kind (a definition only, judged on no automation agent there); the wall that moves to it has none.
        let moving = world.moves_by(&lapse(&world, 1)?, &world.covers()?, "moves to a trigger kind").await?;
        let _refused = refused(writer.apply(moving).await, &Cause::Kind(Rule::Firing(TimedRefusal::NoAutomationAgent)), "a move to a caused kind with no automation agent")?;
        Ok(())
    })
}

#[test]
fn enforced_a_move_to_a_trigger_kind_whose_call_names_an_operation_version_the_wall_does_not_hold_is_refused_jg1415() -> Result<(), Failure> {
    run(async {
        let (_lane, world, writer, _unit) = lapsing().await?;
        let moving = world.moves_by(&lapse(&world, 2)?, &world.covers()?, "moves to a trigger kind").await?;
        let _refused = refused(writer.apply(moving).await, &Cause::Kind(Rule::Firing(TimedRefusal::CallOperationNotHeld)), "a move to a kind that calls stamp version 2")?;
        Ok(())
    })
}
