//! Facts that outlive their declaration and states that remain final: a required fact cannot be retracted after its start, a
//! fixed (write once) fact cannot change or be taken back after its first assertion, a final (settled) state cannot gain an
//! outgoing step in a later version, and the history read reports a transition absent from the version its unit was judged under.

use base::fact::FactValue;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::kind_rules::kinds::{Held, WallKinds};
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use engine::read::HistoryBreakCase;
use fixture::mounted::one;
use fixture::outcome::{denied, ok, run};
use fixture::world::World;
use record::fact::Stance;
use support::failure::Failure;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Shelf, Version};

/// A start of a unit of `version` that states `state` of the world's state attribute.
fn started(version: &Version<Entity>, state: &str) -> Result<Starting, Failure> {
    Ok(Starting::of_version(version)?.stating(FactAsk::new(version.body().state(), FactValue::text(state)?, Stance::Assert)))
}

/// The command that states `state` on `unit`.
fn stepping(world: &World, unit: base::id::Uuid, state_attribute: base::id::Uuid, state: &str) -> Result<Command, Failure> {
    Ok(world.command("moves the unit", Vec::new())?.changing(Changing::new(unit).stating(FactAsk::new(state_attribute, FactValue::text(state)?, Stance::Assert))))
}

/// The command that states or takes back `value` of `attribute` on `unit`.
fn stating(world: &World, unit: base::id::Uuid, attribute: base::id::Uuid, value: &str, stance: Stance) -> Result<Command, Failure> {
    Ok(world.command("states or takes back a fact", Vec::new())?.changing(Changing::new(unit).stating(FactAsk::new(attribute, FactValue::text(value)?, stance))))
}

/// A required fact stays required after the start: a start missing it is refused JG314, a start stating it applies, a change
/// retracting it is refused, and a change to another value is applied.
#[test]
fn enforced_a_required_fact_stays_required_after_the_start() -> Result<(), Failure> {
    run(async {
        let required = base::id::issue();
        let mut world = World::mounting().describes(vec![(required, World::any_text().needing(base::fact::Need::Required))]);
        let (_lane, writer) = one(&mut world).await?;
        let state = world.state_attribute();
        let body = Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open)?.with(required, Sensitivity::NotSensitive)?;
        let (_shelf, version) = Shelf::<Entity>::of(world.project).declared("required", body)?;
        ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the required kind").await?).await, "the wall moves to the required kind")?;
        let missing = Starting::of_version(&version)?.stating(FactAsk::new(state, FactValue::text("active")?, Stance::Assert));
        denied(writer.apply(world.starts(&missing)?).await, &Cause::Record(record::refusal::Refusal::StartWithoutFact), "a start without the required fact")?;
        let start = Starting::of_version(&version)?
            .stating(FactAsk::new(state, FactValue::text("active")?, Stance::Assert))
            .stating(FactAsk::new(required, FactValue::text("one")?, Stance::Assert));
        ok(writer.apply(world.starts(&start)?).await, "a start with the required fact")?;
        let missing_cause = Cause::Kind(Rule::Unit(KindRefusal::StateMissing));
        denied(writer.apply(stating(&world, start.unit(), required, "one", Stance::Retract)?).await, &missing_cause, "a change retracting the required fact")?;
        ok(writer.apply(stating(&world, start.unit(), required, "two", Stance::Assert)?).await, "a change to another value of the required fact")
    })
}

/// A fact marked fixed (write once) may be asserted once after a start that left it out, and is refused on any later change or
/// retract; asserted at the start, it is refused changed or taken back.
#[test]
fn enforced_a_fixed_fact_changes_or_retracts_only_before_its_first_assertion() -> Result<(), Failure> {
    run(async {
        let fixed = base::id::issue();
        let mut world = World::mounting().describes(vec![(fixed, World::any_text())]);
        let (_lane, writer) = one(&mut world).await?;
        let state = world.state_attribute();
        let body = Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open)?
            .with(fixed, Sensitivity::NotSensitive)?
            .fixed(fixed)?;
        let (_shelf, version) = Shelf::<Entity>::of(world.project).declared("fixed", body)?;
        ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the fixed kind").await?).await, "the wall moves to the fixed kind")?;
        let start = Starting::of_version(&version)?.stating(FactAsk::new(state, FactValue::text("active")?, Stance::Assert));
        ok(writer.apply(world.starts(&start)?).await, "a start leaving the fixed fact unstated")?;
        ok(writer.apply(stating(&world, start.unit(), fixed, "one", Stance::Assert)?).await, "the first assertion of the fixed fact")?;
        let fixed_cause = Cause::Kind(Rule::Unit(KindRefusal::FactFixed));
        denied(writer.apply(stating(&world, start.unit(), fixed, "two", Stance::Assert)?).await, &fixed_cause, "a later change of the fixed fact")?;
        denied(writer.apply(stating(&world, start.unit(), fixed, "one", Stance::Retract)?).await, &fixed_cause, "a later retract of the fixed fact")?;
        let at_start = Starting::of_version(&version)?
            .stating(FactAsk::new(state, FactValue::text("active")?, Stance::Assert))
            .stating(FactAsk::new(fixed, FactValue::text("held")?, Stance::Assert));
        ok(writer.apply(world.starts(&at_start)?).await, "a start asserting the fixed fact")?;
        denied(writer.apply(stating(&world, at_start.unit(), fixed, "other", Stance::Assert)?).await, &fixed_cause, "a change of a fixed fact asserted at its start")?;
        denied(writer.apply(stating(&world, at_start.unit(), fixed, "held", Stance::Retract)?).await, &fixed_cause, "a retract of a fixed fact asserted at its start")
    })
}

/// A state marked final (settled) cannot be left: a unit in it cannot move, and a later version adding an outgoing step is
/// refused at declaration.
#[test]
fn enforced_a_final_state_cannot_be_left_or_gain_an_outgoing_step_in_a_later_version() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let state = world.state_attribute();
        let version_one = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "approved")?.settled("approved")?;
        let (shelf, version) = Shelf::<Entity>::of(world.project).declared("final", version_one)?;
        ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the final kind").await?).await, "the wall moves to the final kind")?;
        let start = started(&version, "open")?;
        ok(writer.apply(world.starts(&start)?).await, "a unit starts in open")?;
        ok(writer.apply(stepping(&world, start.unit(), state, "approved")?).await, "the unit moves to approved")?;
        denied(writer.apply(stepping(&world, start.unit(), state, "denied")?).await, &Cause::Kind(Rule::StateStepNotAllowed), "a unit in a final state cannot move")?;
        let version_two = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?
            .then("open", "approved")?
            .then("approved", "denied")?;
        let (_shelf, next) = shelf.declared("final", version_two)?;
        let deployed = world.moves_by(&next, &world.covers()?, "moves to a version reopening approved").await;
        if deployed.is_err() { Ok(()) } else { Err(Failure::missing("a refused deploy that reopens a final state", &deployed)) }
    })
}

/// The history read reports a unit whose history contains a transition absent from the version it was judged under: a unit
/// approves under version 1, a deploy adds approved to denied in version 2, and the unit moves through it.
#[test]
fn enforced_the_history_read_reports_a_transition_absent_from_the_version_the_unit_was_judged_under() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let state = world.state_attribute();
        let version_one = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "approved")?;
        let (shelf, version) = Shelf::<Entity>::of(world.project).declared("history", version_one)?;
        ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the history kind").await?).await, "the wall moves to the history kind")?;
        let start = started(&version, "open")?;
        ok(writer.apply(world.starts(&start)?).await, "a unit starts in open")?;
        ok(writer.apply(stepping(&world, start.unit(), state, "approved")?).await, "the unit approves under version 1")?;
        let version_two = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "approved")?.then("approved", "denied")?;
        let (_shelf, next) = shelf.declared("history", version_two)?;
        ok(writer.apply(world.moves_by(&next, &world.covers()?, "moves to a version adding approved to denied").await?).await, "the wall moves to the version adding approved to denied")?;
        ok(writer.apply(stepping(&world, start.unit(), state, "denied")?).await, "the unit moves from approved to denied under version 2")?;
        let breaks = lane.walls.verify_history(&writer).await?;
        let right = breaks.len() == 1
            && breaks.first().is_some_and(|each| {
                each.unit() == start.unit()
                    && each.kind() == "history"
                    && each.kind_version() == 1
                    && each.from() == "approved"
                    && each.to() == "denied"
                    && each.case() == HistoryBreakCase::Absent
            });
        if right {
            Ok(())
        } else {
            Err(Failure::unequal("the history breaks reported", "the unit's approved to denied transition absent from version 1", &breaks))
        }
    })
}

/// A later kind version that adds an outgoing step from a state a version marked final is refused at declaration and at move,
/// with the named refusal.
#[test]
fn enforced_a_later_version_reopening_a_final_state_is_refused_at_declaration_and_move() -> Result<(), Failure> {
    let (wall, state) = (base::id::issue(), base::id::issue());
    let one = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "approved")?.settled("approved")?;
    let two = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "approved")?.then("approved", "denied")?;
    let (shelf, version_one) = Shelf::<Entity>::of(wall).declared("reopen", one)?;
    let (_shelf, version_two) = shelf.declared("reopen", two)?;
    let row_one = Declaration::of(wall, base::id::issue(), Held::Entity(version_one));
    let row_two = Declaration::of(wall, base::id::issue(), Held::Entity(version_two));
    let declared = WallKinds::of(wall).declared(&row_one)?.declared(&row_two);
    let moved = WallKinds::of(wall).moved(&row_one)?.moved(&row_two);
    let want = Err(Rule::Unit(KindRefusal::FinalStateReopened));
    if declared == want && moved == want {
        Ok(())
    } else {
        Err(Failure::unequal("the refusals of a version reopening a final state", &"FinalStateReopened at declaration and move", &(declared, moved)))
    }
}
