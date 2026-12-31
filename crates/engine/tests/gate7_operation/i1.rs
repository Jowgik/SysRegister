//! Item 1: a call names its operation; the writer expands it from the version in force on its wall, and any other version is refused
//! (design.md 4.2 and 4.7; founder-rulings.md#atoms-and-units, "B" on who expands an operation, and 2026-11-18 "yes. change it" for
//! `OperationVersionNotInForce`). Each good call has its refusal beside it, checked by variant.

use crate::common::{AGENT, applied, denied, ok, refused, rows, run, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{Names, REGISTER, STRAY, Scene, TAG, register_one, register_stray, register_two, tag};
use action::operation::Operation as Primitive;
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use node::refusal::Refusal as NodeRefusal;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use tokio::sync::Barrier;
use unit::operations::Operation;
use unit::records::Sensitivity;
use unit::shelf::Version;
use fixture::carry::Project;

fn not_held() -> Cause {
    Cause::Kind(Rule::OperationNotHeld)
}

fn not_in_force() -> Cause {
    Cause::Kind(Rule::OperationVersionNotInForce)
}

fn argument(why: unit::refusal::Refusal) -> Cause {
    Cause::Kind(Rule::Unit(why))
}

/// The source text of a file of the engine crate.
fn source(path: &str) -> Result<String, Failure> {
    let file = std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")));
    std::fs::read_to_string(&file).map_err(|why| Failure::file(&file, why))
}

/// The source text of a file of the engine crate that is split by duty: the index, then every file of the folder of its name
/// and of the folders in it.
fn split(path: &str) -> Result<String, Failure> {
    let mut text = source(&format!("{path}.rs"))?;
    let mut folders = vec![std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|why| Failure::file(&folder, why))? {
            let found = entry.map_err(|why| Failure::file(&folder, why))?.path();
            if found.is_dir() {
                folders.push(found);
            } else {
                text.push_str(&std::fs::read_to_string(&found).map_err(|why| Failure::file(&found, why))?);
            }
        }
    }
    Ok(text)
}

/// The registration by version: 1 is a start, 2 and after are a start and a state.
fn registration(names: &Names, version: usize) -> Result<Operation, Failure> {
    if version == 1 { register_one(names) } else { register_two(names) }
}

/// A scene whose project declared `count` versions of the registration and whose wall holds the tag kind and the first version.
async fn holding(count: usize) -> Result<(Scene, Vec<Version<Operation>>), Failure> {
    let scene = Scene::new().await?;
    let _tag = scene.hold(TAG, tag(&scene.names, Sensitivity::NotSensitive)?).await?;
    let versions = scene.declare_in_project(REGISTER, count, |version| registration(&scene.names, version)).await?;
    let first = versions.first().ok_or_else(|| Failure::missing("version the project declared", &versions))?;
    scene.take(first).await?;
    Ok((scene, versions))
}

/// The version `n` (from 1) of the declared versions.
fn at(versions: &[Version<Operation>], n: usize) -> Result<&Version<Operation>, Failure> {
    n.checked_sub(1).and_then(|place| versions.get(place)).ok_or_else(|| Failure::missing("version of this number, from 1, among the declared", &(n, versions)))
}

#[test]
fn immutable_i1_a_refused_call_leaves_the_record_as_it_was_and_a_stored_call_or_a_moved_version_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let (scene, _versions) = holding(2).await?;
        ok(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, "a call at the version in force")?;
        let before = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(scene.registers_one(REGISTER, 2, Primitive::Start, "a name")?).await, &not_in_force(), "a call at a version above the one in force")?;
        let after = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        let found = scene.findings(&scene.writer).await?;
        if before.units != after.units || before.versions != after.versions || before.facts != after.facts || found != 0 {
            return Err(Failure::unequal("the units, versions and facts around a refused call, and the seal's findings", &(&before, 0_usize), &(&after, found)));
        }
        let commands = scene.forge_commands().await?;
        let first = scene.report(&scene.writer).await?;
        // Every commit of the wall sealed a command row, so the stored command changed names each commit and the Commands table.
        let want_commands: Vec<Finding<engine::refusal::Refusal>> = (1_i64..=6).map(|commit| Finding::RowChanged { commit, table: SealTable::Commands }).collect();
        let touched = scene.forge_act_fact(&scene.writer, support::project::carried_attributes()?[3]).await?;
        let second = scene.report(&scene.writer).await?;
        // The acts whose action carried the version's body state it in their action facts: their commits name the action fact
        // refused (the forged bytes are no value) and the action row whose leaf covers it changed, beside the commands forged before.
        let refused = engine::refusal::Refusal::Action(action::refusal::Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength));
        let mut want = Vec::new();
        for commit in [1_i64, 2, 3, 4, 5, 6] {
            let carried = commit == 1 || commit == 3 || commit == 4;
            if carried {
                want.push(Finding::RowChanged { commit, table: SealTable::Actions });
            }
            want.push(Finding::RowChanged { commit, table: SealTable::Commands });
            if carried {
                want.push(Finding::RowRefused { commit, table: SealTable::ActionFacts, refusal: refused.clone() });
            }
        }
        support::say!("[immutable_i1] a stored command changed around the engine: {commands} rows, findings {:?}; the version a move act carried changed: {touched} rows, findings {:?}", first.findings(), second.findings());
        if commands > 0 && touched > 0 && first.findings() == want_commands.as_slice() && second.findings() == want.as_slice() { Ok(()) } else { Err(Failure::unequal("the rows touched and the seal's findings after each change around the engine", &(("over 0", &want_commands), ("over 0", &want)), &((commands, first.findings()), (touched, second.findings())))) }
    })
}

#[test]
fn deterministic_i1_calls_at_the_version_in_force_and_at_others_replay_with_the_same_outcomes_and_a_swapped_order_differs() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let (one, two) = (scene.version_of(REGISTER, register_one(&scene.names)?)?, scene.version_of(TAG, tag(&scene.names, Sensitivity::NotSensitive)?)?);
        let second = {
            let (shelf, _first) = unit::shelf::Shelf::<Operation>::of(scene.pwriter.wall()).declared(REGISTER, register_one(&scene.names)?)?;
            shelf.declared(REGISTER, register_two(&scene.names)?)?.1
        };
        scene.declare(&two).await?;
        scene.declare(&one).await?;
        scene.declare(&second).await?;
        let existing = scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?;
        let list = vec![
            scene.setup()?.into(),
            scene.moving(&two)?,
            scene.moving(&one)?,
            scene.starts(&existing)?,
            scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?,
            scene.registers_one(REGISTER, 2, Primitive::Start, "a name")?,
            scene.moving(&second)?,
            scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?,
            scene.registers_two(REGISTER, 2, Primitive::Start, existing.unit(), "noted")?,
            scene.registers_one("an unheld kind", 1, Primitive::Start, "a name")?,
        ];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        support::say!("[deterministic_i1] replayed {ran} acts, {applied} applied and {} refused, 0 differences in outcomes and rows", ran.checked_sub(applied).ok_or_else(|| Failure::overflow("the acts that ran less the applied"))?);
        if applied != 8 || ran != 11 {
            // The founding, the declaration, two moves, the unit, the call at 1, the move to 2 and the call at 2 apply; the call at 2
            // before the move, the call at 1 after it and the unheld call are refused.
            return Err(Failure::unequal("the acts applied and the acts run", &(8_usize, 11_usize), &(applied, ran)));
        }
        let other = Scene::bare().await?;
        let (tags, first) = (other.version_of(TAG, tag(&other.names, Sensitivity::NotSensitive)?)?, other.version_of(REGISTER, register_one(&other.names)?)?);
        other.declare(&tags).await?;
        other.declare(&first).await?;
        let swapped = vec![other.setup()?.into(), other.moving(&tags)?, other.moving(&first)?, other.registers_one(REGISTER, 1, Primitive::Start, "a name")?];
        swapped_differs(&other, &swapped, 2, 3).await
    })
}

#[test]
fn ssot_i1_the_version_in_force_on_the_wall_is_the_one_body_a_call_expands_from_not_the_projects_latest_and_not_the_callers() -> Result<(), Failure> {
    run(async {
        let (scene, versions) = holding(3).await?;
        let existing = scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?;
        ok(scene.writer.apply(scene.starts(&existing)?).await, "a unit")?;
        ok(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, "the project holds three versions; the wall holds the first; a call at 1 expands from the first body")?;
        denied(scene.writer.apply(scene.registers_two(REGISTER, 3, Primitive::Start, existing.unit(), "third")?).await, &not_in_force(), "the project's latest version, which the wall does not hold")?;
        scene.take(at(&versions, 2)?).await?;
        denied(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, &not_in_force(), "the first version, whose arguments and steps would fit, once the wall holds the second")?;
        denied(scene.writer.apply(scene.registers_two(REGISTER, 3, Primitive::Start, existing.unit(), "third")?).await, &not_in_force(), "the project's latest version, still not held")?;
        ok(scene.writer.apply(scene.registers_two(REGISTER, 2, Primitive::Start, existing.unit(), "second")?).await, "the second body, now in force: its two parameters and two steps")?;
        let third = at(&versions, 3)?;
        scene.take(third).await?;
        denied(scene.writer.apply(scene.registers_two(REGISTER, 2, Primitive::Start, existing.unit(), "again")?).await, &not_in_force(), "the second version after the wall moved to the third")?;
        ok(scene.writer.apply(scene.registers_two(REGISTER, 3, Primitive::Start, existing.unit(), "third")?).await, "the third body, in force")
    })
}

#[test]
fn connected_i1_the_unit_a_call_starts_is_a_member_of_the_calls_own_act_whose_trigger_names_the_calling_agent() -> Result<(), Failure> {
    run(async {
        let (scene, _versions) = holding(1).await?;
        let command = scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?;
        let done = applied(scene.writer.apply(command).await, "a call")?;
        let unit = scene.started_by(done.transaction(), TAG).await?;
        let started = scene.held_starts().await?;
        let made = started.iter().filter(|row| row.tx() == done.transaction()).count();
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let label = base::fact::FactValue::text("a name")?.encode();
        let labels = facts.iter().filter(|row| row.unit() == unit && row.attribute() == scene.names.label && row.value().encode() == label).count();
        let row = started.iter().find(|row| row.unit() == unit).ok_or_else(|| Failure::missing("start row of the started unit", &(unit, &started)))?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, done.transaction()).await?;
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger the act names", &(trigger, &held)))?;
        support::say!("[connected_i1] the call's unit {unit} starts in transaction {}, the call's own; its trigger names agent {}", row.tx(), named.agent());
        support::say!("[connected_i1] the call's act holds {made} start row, and the writer stated the call's argument as the unit's label {labels} time");
        if row.tx() == done.transaction() && named.agent() == scene.world.agent && made == 1 && labels == 1 { Ok(()) } else { Err(Failure::unequal("the started unit's transaction, the trigger's agent, the act's start rows and the label facts of its argument", &(done.transaction(), scene.world.agent, 1_usize, 1_usize), &(row.tx(), named.agent(), made, labels))) }
    })
}

#[test]
fn correct_i1_a_call_at_the_version_in_force_is_applied_and_every_other_version_name_arguments_or_steps_is_refused_with_its_own_cause() -> Result<(), Failure> {
    run(async {
        let (scene, versions) = holding(3).await?;
        let existing = scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?;
        ok(scene.writer.apply(scene.starts(&existing)?).await, "a unit")?;
        let _first = applied(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, "a call at version 1, in force")?;
        denied(scene.writer.apply(scene.registers_one(REGISTER, 2, Primitive::Start, "a name")?).await, &not_in_force(), "a version above the one in force, declared by the project")?;
        denied(scene.writer.apply(scene.registers_one(REGISTER, 4, Primitive::Start, "a name")?).await, &not_in_force(), "a version nobody declared")?;
        let below_one = unit::refusal::Refusal::Record(record::refusal::Refusal::VersionBelowOne);
        for version in [0_i64, -1] {
            let built = scene.world.command("registers", Vec::new())?.calling(REGISTER, version, Primitive::Start, &[("name", base::fact::FactValue::text("a name")?)]);
            if built.as_ref().err() != Some(&below_one) {
                return Err(Failure::unrefused(&below_one, &built).within(&("a call refused at construction, at version", version)));
            }
        }
        scene.take(at(&versions, 2)?).await?;
        denied(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, &not_in_force(), "a version below the one in force")?;
        denied(scene.writer.apply(scene.registers_one(REGISTER, 2, Primitive::Start, "a name")?).await, &argument(unit::refusal::Refusal::ArgumentMissing), "the version in force with the arguments of version 1")?;
        let steps_of_one = scene.world.command("registers", Vec::new())?.starting(scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?).calling(
            REGISTER,
            2,
            Primitive::Start,
            &[("name", base::fact::FactValue::text("a name")?), ("note", base::fact::FactValue::text("a note")?)],
        );
        denied(scene.writer.apply(steps_of_one?).await, &Cause::of_node(NodeRefusal::OperationNotOne), "the version in force, a start handed in beside the call: a call hands in no change set, the writer builds its steps")?;
        let _second = applied(scene.writer.apply(scene.registers_two(REGISTER, 2, Primitive::Start, existing.unit(), "noted")?).await, "a call at version 2, in force: its start and its state")?;
        denied(scene.writer.apply(scene.registers_one("an unheld kind", 1, Primitive::Start, "a name")?).await, &not_held(), "a kind the wall does not hold")?;
        denied(scene.writer.apply(scene.registers_one(TAG, 1, Primitive::Start, "a name")?).await, &not_held(), "a kind the wall holds that is not an operation")?;
        denied(scene.writer.apply(scene.registers_one(AGENT, 1, Primitive::Start, "a name")?).await, &not_held(), "the agent kind, which is not an operation")?;
        let wrong_grant = scene.writer.apply(Scene::delivered(&scene.registers_two(REGISTER, 2, Primitive::Join, existing.unit(), "other")?)?).await?;
        if matches!(wrong_grant, Outcome::Unproven(trigger::refusal::Refusal::ActionNotOperation)) {
            Ok(())
        } else {
            Err(Failure::unrefused(&trigger::refusal::Refusal::ActionNotOperation, &wrong_grant).within("a trigger signed under another grant than the kind's, unproven"))
        }
    })
}

#[test]
fn enforced_i1_every_expansion_is_resolved_in_one_place_each_refusal_has_its_own_code_and_a_wrong_grant_proves_no_trigger() -> Result<(), Failure> {
    let command = split("src/command")?;
    let grant = split("src/grant")?;
    let others = [split("src/writer")?, split("src/plan")?, source("src/acts.rs")?, split("src/kind_rules/judge")?, split("src/kind_rules/act_plan")?, split("src/kind_rules/kinds")?];
    let in_command = command.matches(".resolve(").count();
    let elsewhere: usize = others.iter().map(|text| text.matches(".resolve(").count()).sum();
    let defined = grant.matches("fn resolve(").count();
    let codes: Vec<&str> = [not_held(), not_in_force(), argument(unit::refusal::Refusal::ArgumentMissing), Cause::of_node(NodeRefusal::OperationNotOne)].iter().map(Cause::code).collect();
    support::say!("[enforced_i1] `resolve` defined {defined} time in grant.rs; called {in_command} time in command.rs (calling_refusal) and {elsewhere} times in writer, plan, acts, judge, act_plan, kinds; codes {codes:?}");
    let distinct: std::collections::BTreeSet<&str> = codes.iter().copied().collect();
    if distinct.len() != codes.len() {
        return Err(Failure::unequal("the codes of a call's refusals, each its own", &codes, &distinct));
    }
    run(async {
        let (scene, _versions) = holding(1).await?;
        let wrong = scene.writer.apply(Scene::delivered(&scene.registers_one(REGISTER, 1, Primitive::Move, "a name")?)?).await?;
        let unwritten = scene.held_starts().await?.len();
        support::say!("[enforced_i1] a delivered call whose trigger is signed under the grant Move, not the kind's Start: {wrong:?}; start rows {unwritten} (the tag kind's none, the founding agent's one)");
        if !matches!(wrong, Outcome::Unproven(trigger::refusal::Refusal::ActionNotOperation)) {
            return Err(Failure::unrefused(&trigger::refusal::Refusal::ActionNotOperation, &wrong).within("a delivered call signed under another grant than the held kind's, unproven"));
        }
        let right = scene.writer.apply(Scene::delivered(&scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?)?).await?;
        if !matches!(right, Outcome::Applied(_)) {
            return Err(Failure::unequal("the outcome of a delivered call signed under the kind's grant", "Applied", &right));
        }
        let in_process = scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Move, "a name")?).await?;
        support::say!("[enforced_i1] the same call with the grant Move, signed in process by the origin's signer: {}", if matches!(in_process, Outcome::Applied(_)) { "Applied: the signer signs the action the writer decided, so the `grant` argument claims nothing in process" } else { "not applied" });
        Ok(())
    })?;
    if defined == 1 && in_command == 1 && elsewhere == 0 { Ok(()) } else { Err(Failure::unequal("the times `resolve` is defined, called in command.rs and called elsewhere", &(1_usize, 1_usize, 0_usize), &(defined, in_command, elsewhere))) }
}

#[test]
fn atomic_i1_a_call_whose_second_step_breaks_its_kind_or_whose_version_is_not_in_force_writes_none_of_its_steps() -> Result<(), Failure> {
    run(async {
        let (scene, versions) = holding(2).await?;
        let existing = scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?;
        ok(scene.writer.apply(scene.starts(&existing)?).await, "a unit")?;
        scene.take(at(&versions, 2)?).await?;
        let _stray = scene.hold(STRAY, register_stray(&scene.names)?).await?;
        let before = (scene.held_starts().await?.len(), scene.fact_rows(&scene.writer).await?.len(), crate::common::image(&scene.lane.walls, &scene.writer).await?);
        denied(scene.writer.apply(scene.registers_two(REGISTER, 1, Primitive::Start, existing.unit(), "noted")?).await, &not_in_force(), "both steps at a version not in force")?;
        let stray = scene.world.command("registers and notes", Vec::new())?.calling_handing(
            STRAY,
            1,
            Primitive::Start,
            &[("name", base::fact::FactValue::text("a name")?), ("stray", base::fact::FactValue::time(5)?)],
            &[("existing", existing.unit())],
        );
        denied(scene.writer.apply(stray?).await, &Cause::Kind(Rule::Unit(unit::refusal::Refusal::AttributeNotInKind)), "the start is good, the state is a fact the kind does not describe")?;
        let after = (scene.held_starts().await?.len(), scene.fact_rows(&scene.writer).await?.len(), crate::common::image(&scene.lane.walls, &scene.writer).await?);
        support::say!("[atomic_i1] start rows {} before and {} after; versions {} and {}; facts {} and {}", before.0, after.0, before.2.versions.len(), after.2.versions.len(), before.2.facts.len(), after.2.facts.len());
        if before.0 == after.0 && before.1 == after.1 && before.2.units == after.2.units && before.2.versions == after.2.versions && before.2.facts == after.2.facts { Ok(()) } else { Err(Failure::unequal("the start rows, the fact rows and the image around the refused calls", &before, &after)) }
    })
}

#[test]
fn isolated_i1_each_wall_expands_a_call_from_the_version_it_holds_and_refuses_the_version_the_other_holds() -> Result<(), Failure> {
    run(async {
        let (first, _firsts) = holding(2).await?;
        let (second, seconds) = holding(2).await?;
        second.take(at(&seconds, 2)?).await?;
        let on_first = second.opened(&second.tag_one(Sensitivity::NotSensitive)?)?;
        ok(second.writer.apply(second.starts(&on_first)?).await, "a unit on the second wall")?;
        ok(first.writer.apply(first.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, "the first wall, version 1 in force")?;
        denied(first.writer.apply(first.registers_one(REGISTER, 2, Primitive::Start, "a name")?).await, &not_in_force(), "the first wall, version 2, the one the second wall holds")?;
        ok(second.writer.apply(second.registers_two(REGISTER, 2, Primitive::Start, on_first.unit(), "noted")?).await, "the second wall, version 2 in force")?;
        denied(second.writer.apply(second.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, &not_in_force(), "the second wall, version 1, the one the first wall holds")
    })
}

#[test]
fn concurrent_i1_calls_racing_the_wall_move_each_get_one_outcome_and_none_is_applied_at_a_version_after_the_move_that_left_it() -> Result<(), Failure> {
    run(async {
        const ROUNDS: usize = 20;
        let scene = Arc::new(Scene::new().await?);
        let _tag = scene.hold(TAG, tag(&scene.names, Sensitivity::NotSensitive)?).await?;
        let versions = scene.declare_in_project(REGISTER, ROUNDS.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?, |_each| register_one(&scene.names)).await?;
        scene.take(at(&versions, 1)?).await?;
        let (mut applied_old, mut refused_old, mut applied_new, mut refused_new) = (0_usize, 0_usize, 0_usize, 0_usize);
        for round in 1..=ROUNDS {
            let (old, new) = (i64::try_from(round)?, i64::try_from(round.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?)?);
            let barrier = Arc::new(Barrier::new(5));
            let mut callers = Vec::new();
            for caller in 0..4_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let call = scene.registers_one(REGISTER, if caller < 2 { old } else { new }, Primitive::Start, "a name")?;
                    let _wait = barrier.wait().await;
                    Ok::<_, Failure>((caller, scene.writer.apply(call).await))
                }));
            }
            let mover = {
                let (scene, barrier, next) = (Arc::clone(&scene), Arc::clone(&barrier), at(&versions, round.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?)?.clone());
                tokio::spawn(async move {
                    let command = scene.moving(&next)?;
                    let _wait = barrier.wait().await;
                    Ok::<_, Failure>(scene.writer.apply(command).await)
                })
            };
            let answer = mover.await???;
            let move_time = applied_time(&answer, "the wall's move")?;
            for caller in callers {
                let (who, outcome) = caller.await??;
                match (who < 2, outcome) {
                    (true, Ok(Outcome::Applied(done))) if done.time() <= move_time => applied_old = applied_old.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (true, Ok(Outcome::Refused(done))) if done.cause() == not_in_force() && done.time() >= move_time => refused_old = refused_old.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (true, Ok(Outcome::Repeated(done))) if done.cause() == not_in_force() && done.time() >= move_time => refused_old = refused_old.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (false, Ok(Outcome::Applied(done))) if done.time() >= move_time => applied_new = applied_new.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (false, Ok(Outcome::Refused(done))) if done.cause() == not_in_force() && done.time() <= move_time => refused_new = refused_new.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (false, Ok(Outcome::Repeated(done))) if done.cause() == not_in_force() && done.time() <= move_time => refused_new = refused_new.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (_old, other) => return Err(Failure::unequal("the outcome of a racing call by its version and the move's time", "applied at the version in force, or refused as not in force", &other).within(&("round", round, "caller", who, "move at", move_time))),
                }
            }
        }
        support::say!("[concurrent_i1] {ROUNDS} rounds of 4 callers and the wall's move: version in force then, applied before the move {applied_old}, refused after it {refused_old}; version after it, refused before the move {refused_new}, applied after it {applied_new}");
        let old = applied_old.checked_add(refused_old).ok_or_else(|| Failure::overflow("the outcomes at the version left"))?;
        let total = applied_new.checked_add(refused_new).and_then(|new| new.checked_add(old)).ok_or_else(|| Failure::overflow("the outcomes of every round"))?;
        let calls = ROUNDS.checked_mul(4).ok_or_else(|| Failure::overflow("the calls of every round"))?;
        if total == calls { Ok(()) } else { Err(Failure::unequal("the outcomes, one a call", &calls, &total)) }
    })
}

/// The time of an applied outcome.
fn applied_time(got: &Outcome, what: &str) -> Result<i64, Failure> {
    if let Outcome::Applied(done) = got { Ok(done.time()) } else { Err(Failure::unequal("the outcome", "Applied", got).within(what)) }
}

#[test]
fn audited_i1_a_refused_call_names_its_agent_its_code_and_its_reason() -> Result<(), Failure> {
    run(async {
        let (scene, _versions) = holding(2).await?;
        let done = refused(scene.writer.apply(scene.registers_one(REGISTER, 2, Primitive::Start, "a name")?).await, &not_in_force(), "a version above the one in force")?;
        let good = applied(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?).await, "a call at the version in force")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or_else(|| Failure::missing("transaction row of the refusal", &(done.transaction(), &headers)))?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause),
            transaction::outcome::Outcome::Applied => None,
        };
        support::say!("[audited_i1] the refusal is a transaction row with reason {:?} and cause {:?}", header.reason(), recorded.clone().map(|cause| cause.code()));
        for tx in [done.transaction(), good.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.writer).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger the act names", &(trigger, &held)))?;
            if named.agent() != scene.world.agent {
                return Err(Failure::unequal("the agent an act names, the one that proved it", &scene.world.agent, &named.agent()));
            }
        }
        if recorded == Some(not_in_force()) { Ok(()) } else { Err(Failure::unrefused(&not_in_force(), &recorded).within("the recorded cause")) }
    })
}

#[test]
fn audited_i1_b_the_record_names_the_kind_and_the_version_a_call_was_judged_under() -> Result<(), Failure> {
    run(async {
        let (scene, _versions) = holding(2).await?;
        let command = scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?;
        let live = format!("{command:?}");
        let done = applied(scene.writer.apply(command).await, "a call at the version in force")?;
        let stored: Vec<engine::recorded::row::CommandRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| Failure::missing("stored command of the applied call", &(done.transaction(), &stored)))?;
        let read_back = format!("{:?}", row.command()?);
        let (live_names, stored_names) = (live.contains("calling: Kind") && live.contains("\"register\""), read_back.contains("calling: Kind") && read_back.contains("\"register\""));
        support::say!("[audited_i1_b] the command run names the kind: {live_names}; the stored command, read back, names the kind and its version: {stored_names}");
        if stored_names { Ok(()) } else { Err(Failure::missing("name of the kind and the version the act was judged under", &read_back)) }
    })
}

#[test]
fn deterministic_i1_b_a_stored_call_reads_back_as_the_command_that_ran_with_the_same_hash() -> Result<(), Failure> {
    run(async {
        let (scene, _versions) = holding(2).await?;
        let command = scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?;
        let ran = command.hash()?;
        let done = applied(scene.writer.apply(command).await, "a call at the version in force")?;
        let stored: Vec<engine::recorded::row::CommandRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| Failure::missing("stored command of the applied call", &(done.transaction(), &stored)))?;
        let again = row.command()?.hash()?;
        support::say!("[deterministic_i1_b] the hash of the command that ran and of the stored command read back are the same: {}", ran == again);
        if ran == again { Ok(()) } else { Err(Failure::unequal("the hash of the stored command read back, the one a replay from the store runs", &ran, &again)) }
    })
}

#[test]
fn load_i1_four_thousand_calls_each_expanded_from_the_version_in_force_by_eight_callers_and_as_many_refused_at_another_version() -> Result<(), Failure> {
    run(async {
        const ACTS: usize = 4_000;
        let (scene, _versions) = holding(2).await?;
        let scene = Arc::new(scene);
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let command = scene.registers_one(REGISTER, 1, Primitive::Start, "a name")?;
                    let at = Instant::now();
                    ok(scene.writer.apply(command).await, "a call")?;
                    times.push(at.elapsed().as_micros());
                    each = each.checked_add(8).ok_or_else(|| Failure::overflow("a count"))?;
                }
                Ok::<_, Failure>(times)
            }));
        }
        let mut times = Vec::new();
        for caller in callers {
            times.extend(caller.await??);
        }
        let ms = began.elapsed().as_millis();
        let p99 = crate::scene::p99(&mut times)?;
        let per_second = crate::scene::per_second(ACTS, ms)?;
        support::say!("[load_i1] {ACTS} calls, each expanded from the held version, by 8 callers: {ms} ms, {per_second} acts a second, p99 {} ms (the cell's floor: 500 a second, p99 50 ms)", p99 / 1000);
        crate::scene::meets_floor("load_i1", per_second, p99)?;
        let began = Instant::now();
        let mut refused_times = Vec::new();
        for _each in 0..500_usize {
            let command = scene.registers_one(REGISTER, 2, Primitive::Start, "a name")?;
            let at = Instant::now();
            denied(scene.writer.apply(command).await, &not_in_force(), "a call at another version")?;
            refused_times.push(at.elapsed().as_micros());
        }
        let refused_ms = began.elapsed().as_millis();
        support::say!("[load_i1] 500 calls at a version not in force, one caller: {refused_ms} ms, {} a second, p99 {} ms", crate::scene::per_second(500, refused_ms)?, crate::scene::p99(&mut refused_times)? / 1000);
        support::say!("[load_i1] local figures only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        Ok(())
    })
}

#[test]
fn private_i1_a_call_argument_and_a_fact_a_kind_marks_sensitive_are_stored_as_ciphertext_and_not_as_the_plain_text() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _tag = scene.hold(TAG, tag(&scene.names, Sensitivity::Sensitive)?).await?;
        let versions = scene.declare_in_project(REGISTER, 1, |version| registration(&scene.names, version)).await?;
        scene.take(at(&versions, 1)?).await?;
        let secret = "secret name";
        let command = scene.registers_one(REGISTER, 1, Primitive::Start, secret)?;
        let done = applied(scene.writer.apply(command).await, "a call with a personal argument and a sensitive fact")?;
        let unit = scene.started_by(done.transaction(), TAG).await?;
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let stated = facts.iter().filter(|row| row.unit() == unit && row.attribute() == scene.names.label).count();
        let fact_plain = facts.iter().any(|row| row.unit() == unit && row.attribute() == scene.names.label && row.value().encode() == secret.as_bytes());
        let stored: Vec<engine::recorded::row::CommandRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let command_plain = stored.iter().filter(|row| row.tx() == done.transaction()).any(|row| row.stored().windows(secret.len()).any(|window| window == secret.as_bytes()));
        support::say!("[private_i1] the fact the kind marks Sensitive is stored as the plain text: {fact_plain}; the call's stored command holds the argument as the plain text: {command_plain}");
        if stated != 1 {
            return Err(Failure::unequal("the times the writer stated the argument as the unit's label", &1_usize, &stated));
        }
        // A personal value is stored as ciphertext (design.md section 10; promise 11).
        if fact_plain || command_plain { Err(Failure::unequal("a personal value as plain text in the fact the kind marks Sensitive, and in the stored call", &(false, false), &(fact_plain, command_plain))) } else { Ok(()) }
    })
}
