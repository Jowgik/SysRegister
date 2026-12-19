//! Item 2: a move may skip versions, is judged against the version moved to, and is refused naming every unit or node that blocks it
//! (design.md 4.7; founder-rulings.md#atoms-and-units, 2026-11-18: "if all of the versions are expand only, then moving directly to
//! v3 is ok", "even a removal must be compatible", "refuse a new version while any node breaks it"). The kind `stage` has five
//! versions: 1 names open and closed; 2 adds s2; 3 adds s3; 4 drops both; 5 names s2 again.

use unit::records::Stateful;
use crate::common::{applied, denied, image, ok, refused, run, shown, trigger_of, triggers};
use crate::fixture::{MEMBER, STAGE, declared_versions_of, nth, staged};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{GROUP, Names, Scene, text};
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, Command, Starting};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Barrier;
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};

fn cause(rule: Rule) -> Cause {
    Cause::Kind(rule)
}

/// The five versions of `stage`.
async fn five(scene: &Scene) -> Result<Vec<Version<Entity>>, String> {
    let names = &scene.names;
    let bodies = [
        staged(names, &["open", "closed"])?,
        staged(names, &["open", "closed", "s2"])?,
        staged(names, &["open", "closed", "s2", "s3"])?,
        staged(names, &["open", "closed"])?,
        staged(names, &["open", "closed", "s2"])?,
    ];
    declared_versions_of(scene, STAGE, &bodies).await
}

/// A node kind: a node in the state open, of members in the state active or idle; an open node holds at least `least` active
/// members, and the two optional connection rules are declared as asked.
fn group_of(names: &Names, least: Count, pairs: bool, duplicates: bool) -> Result<Membership, String> {
    let mut stating = Membership::stating(names.node_state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active", "idle"], Direction::Flat).map_err(shown)?;
    stating = stating.rule("open", "active", least, Count::any()).map_err(shown)?;
    stating = stating.rule("open", "idle", Count::any(), Count::any()).map_err(shown)?;
    let mut kind = stating.declared().map_err(shown)?;
    if pairs {
        kind = kind.pairs_once();
    }
    if duplicates {
        kind = kind.no_duplicate_nodes();
    }
    Ok(kind)
}

/// The scene's wall holds the member kind and version 1 of the node kind of `groups`; the versions are returned.
async fn grouped(scene: &Scene, groups: &[Membership]) -> Result<Vec<Version<Membership>>, String> {
    let _member = scene.hold(MEMBER, staged(&scene.names, &["active", "idle"])?).await?;
    let versions = declared_versions_of(scene, GROUP, groups).await?;
    scene.take(nth(&versions, 1)?).await?;
    Ok(versions)
}

fn sorted(mut ids: Vec<Uuid>) -> Vec<Uuid> {
    ids.sort();
    ids
}

/// The commands of a wall that takes version 2, starts a unit, brings it to s2 and is asked for versions 4 and 5.
fn script(scene: &Scene, versions: &[Version<Entity>], unit: &Starting) -> Result<Vec<Command>, String> {
    Ok(vec![
        scene.setup()?.into(),
        scene.moving(nth(versions, 2)?)?,
        scene.starts(unit)?,
        scene.stepping(unit.unit(), "closed")?,
        scene.stepping(unit.unit(), "s2")?,
        scene.moving(nth(versions, 4)?)?,
        scene.moving(nth(versions, 5)?)?,
    ])
}

/// What the record holds that a refusal could name its blockers in: transaction rows, trigger rows, path rows and action facts.
async fn record_of(scene: &Scene) -> Result<Vec<String>, String> {
    let held = image(&scene.lane.walls, &scene.writer).await?;
    let mut all = held.headers;
    all.extend(held.triggers);
    all.extend(held.paths);
    all.extend(scene.fact_rows(&scene.writer).await?);
    Ok(all)
}

#[test]
fn immutable_i2_a_refused_move_changes_no_row_and_a_skip_rewrites_no_unit() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 1)?).await?;
        let unit = scene.stood(nth(&versions, 1)?, &["open", "closed"]).await?;
        scene.take(nth(&versions, 3)?).await?;
        let _blocked = scene.stood(nth(&versions, 3)?, &["open", "closed", "s2"]).await?;
        let before = (image(&scene.lane.walls, &scene.writer).await?, scene.fact_rows(&scene.writer).await?);
        denied(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "a move to the version that drops s2 while a unit is in it")?;
        let after = (image(&scene.lane.walls, &scene.writer).await?, scene.fact_rows(&scene.writer).await?);
        let held = scene.held_starts().await?.iter().find(|row| row.unit() == unit.unit()).map(|row| (row.under().name().to_owned(), row.under().version()));
        println!("[immutable_i2] the refused move left every table of the record but the refusal's own rows as it was; the unit started under version 1 and skipped over holds {held:?}");
        let moved_only = before.0.units == after.0.units && before.0.versions == after.0.versions && before.0.facts == after.0.facts && before.0.holdings == after.0.holdings && before.1 == after.1;
        if moved_only && held == Some((String::from(STAGE), 1)) && scene.findings(&scene.writer).await? == 0 { Ok(()) } else { Err(String::from("a refused or skipping move changed a unit, a version, a fact, a holding or an action fact")) }
    })
}

#[test]
fn deterministic_i2_skips_and_a_refused_move_replay_to_the_same_outcomes_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let versions = five(&scene).await?;
        let unit = crate::scene::started(nth(&versions, 2)?)?.stating(text(scene.names.state, "open")?);
        let list = script(&scene, &versions, &unit)?;
        let (ran, kept) = same_in_order(&scene, &list).await?;
        println!("[deterministic_i2] a wall that skipped to 2 and to 5 and was refused 4 replayed {ran} acts, {kept} applied, 0 differences");
        if (ran, kept) != (8, 7) {
            return Err(format!("{ran} acts, {kept} applied"));
        }
        let other = Scene::bare().await?;
        let versions = five(&other).await?;
        let unit = crate::scene::started(nth(&versions, 2)?)?.stating(text(other.names.state, "open")?);
        let list = script(&other, &versions, &unit)?;
        swapped_differs(&other, &list, 5, 6).await
    })
}

#[test]
fn ssot_i2_the_units_that_block_a_move_are_derived_from_the_unit_rows_and_no_row_holds_them() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        let mut in_s2 = Vec::new();
        for _each in 0..3 {
            in_s2.push(scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?.unit());
        }
        let _closed = scene.stood(nth(&versions, 2)?, &["open", "closed"]).await?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 4)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let versions_held: Vec<record::state::VersionRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::record::state::VersionColumn::Table).await?;
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let mut derived = Vec::new();
        for start in scene.held_starts().await?.iter().filter(|row| row.under().name() == STAGE) {
            let last = versions_held.iter().filter(|row| row.unit() == start.unit()).max_by_key(|row| row.version()).ok_or("a unit has no version")?;
            let state = facts.iter().find(|fact| fact.unit() == start.unit() && fact.tx() == last.tx() && fact.attribute() == scene.names.state).ok_or("a unit's last version states no state")?;
            if state.value().encode() != b"open" && state.value().encode() != b"closed" {
                derived.push(start.unit());
            }
        }
        println!("[ssot_i2] the writer names {} units for the move to version 4; the unit rows (last version's state fact) give {}", named.len(), derived.len());
        if sorted(named) == sorted(derived.clone()) && sorted(derived) == sorted(in_s2) { Ok(()) } else { Err(String::from("the blockers the writer names are not the units the rows put in a state version 4 does not name")) }
    })
}

#[test]
fn connected_i2_every_blocker_is_a_unit_the_wall_started_or_a_node_it_began() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        let groups = [group_of(&scene.names, Count::any(), false, false)?, group_of(&scene.names, Count::at_least(2), false, false)?];
        let node_versions = grouped(&scene, &groups).await?;
        scene.take(nth(&versions, 2)?).await?;
        let unit = scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?;
        let (x, y, z) = (scene.member().await?, scene.member().await?, scene.member().await?);
        let _full = scene.begun(1, &[&x, &y]).await?;
        let small = scene.begun(1, &[&z]).await?;
        let by_unit = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 4)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let by_node = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&node_versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let starts: Vec<Uuid> = scene.held_starts().await?.iter().map(|row| row.unit()).collect();
        println!("[connected_i2] the move to version 4 is blocked by {by_unit:?}, a started unit: {}; the move of the node kind to version 2 by {by_node:?}, the node begun: {}", by_unit == [unit.unit()] && starts.contains(&unit.unit()), by_node == [small]);
        if by_unit == [unit.unit()] && starts.contains(&unit.unit()) && by_node == [small] { Ok(()) } else { Err(format!("units {by_unit:?}, nodes {by_node:?}")) }
    })
}

#[test]
fn correct_i2_a_wall_skips_versions_and_a_move_is_judged_against_the_version_moved_to_not_one_it_passes_over() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 1)?).await?;
        let _held = scene.stood(nth(&versions, 1)?, &["open", "closed"]).await?;
        scene.take(nth(&versions, 3)?).await?;
        for _each in 0..3 {
            let _unit = scene.stood(nth(&versions, 3)?, &["open", "closed", "s2"]).await?;
        }
        denied(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "version 4 drops s2 while three units are in it")?;
        scene.take(nth(&versions, 5)?).await?;
        denied(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::VersionRepeated), "back to version 4 below 5")?;
        denied(scene.writer.apply(scene.moving(nth(&versions, 5)?)?).await, cause(Rule::VersionRepeated), "version 5 again")?;
        let fresh = Scene::new().await?;
        let again = five(&fresh).await?;
        fresh.take(nth(&again, 5)?).await?;
        println!("[correct_i2] 1 to 3 skipped version 2 and applied; 4 refused (JG1259) while 3 units are in s2; 5 applied past 4; 4 and 5 then refused (JG1254); a wall of none moved straight to 5");
        Ok(())
    })
}

#[test]
fn correct_i2_the_writer_names_every_unit_and_every_node_that_blocks_a_move_in_the_order_of_their_ids() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        let groups = [group_of(&scene.names, Count::any(), false, false)?, group_of(&scene.names, Count::at_least(2), false, false)?];
        let node_versions = grouped(&scene, &groups).await?;
        scene.take(nth(&versions, 3)?).await?;
        let mut units = Vec::new();
        for _each in 0..4 {
            units.push(scene.stood(nth(&versions, 3)?, &["open", "closed", "s2"]).await?.unit());
        }
        let _closed = scene.stood(nth(&versions, 3)?, &["open", "closed"]).await?;
        let (a, b, c, d) = (scene.member().await?, scene.member().await?, scene.member().await?, scene.member().await?);
        let _two = scene.begun(1, &[&a, &b]).await?;
        let one = scene.begun(1, &[&c]).await?;
        let other = scene.begun(1, &[&d]).await?;
        let before = scene.fact_rows(&scene.writer).await?;
        let by_unit = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 4)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let by_node = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&node_versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let free = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 5)?)?, base::id::issue(), 0).await.map_err(shown)?;
        println!("[correct_i2] the move to 4 is blocked by {} units (the four in s2, none in closed); the node kind's move to 2 by {} nodes (those of one member); the move to 5 by {}", by_unit.len(), by_node.len(), free.len());
        denied(scene.writer.apply(scene.moving(nth(&node_versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "a node of one member under a version that wants two")?;
        if by_unit == sorted(units.clone()) && by_node == sorted(vec![one, other]) && free.is_empty() && scene.fact_rows(&scene.writer).await? == before { Ok(()) } else { Err(format!("units {by_unit:?} for {units:?}; nodes {by_node:?}; free {free:?}")) }
    })
}

#[test]
fn correct_i2_the_refusal_of_a_move_itself_names_every_unit_that_blocks_it() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        let mut units = Vec::new();
        for _each in 0..3 {
            units.push(scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?.unit());
        }
        let before = record_of(&scene).await?;
        let done = refused(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "version 4 drops s2")?;
        let after = record_of(&scene).await?;
        let fresh: Vec<&String> = after.iter().filter(|row| !before.contains(row)).collect();
        let shown_done = format!("{done:?}");
        let named = units.iter().filter(|unit| shown_done.contains(&unit.to_string()) || fresh.iter().any(|row| row.contains(&unit.to_string()))).count();
        println!("[correct_i2] the refusal recorded {} new rows and the outcome {shown_done}; of the {} blocking units it names {named}", fresh.len(), units.len());
        if named == units.len() { Ok(()) } else { Err(format!("the refusal records its cause (JG1259) and names {named} of the {} units that block the move: the names are asked of Writer::blocking afterwards (finding 1)", units.len())) }
    })
}

#[test]
fn correct_i2_a_move_to_a_version_with_pair_uniqueness_is_refused_while_a_pair_repeats_across_nodes() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let groups = [group_of(&scene.names, Count::any(), false, false)?, group_of(&scene.names, Count::any(), true, false)?];
        let versions = grouped(&scene, &groups).await?;
        let (x, y) = (scene.member().await?, scene.member().await?);
        let first = scene.begun(1, &[&x, &y]).await?;
        let second = scene.begun(1, &[&x, &y]).await?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        println!("[correct_i2] nodes {first} and {second} hold the pair x, y; the move to the version with pair uniqueness is blocked by {named:?}");
        denied(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "a wall that holds one pair in two nodes moves to the version that declares pair uniqueness")
            .map_err(|failure| format!("{failure}; judge.rs `blockers` judges each node of the kind alone (`admits` over a map of one node), so a pair repeated across nodes is not seen (finding 2)"))
    })
}

#[test]
fn correct_i2_a_move_to_a_version_that_refuses_duplicate_nodes_is_refused_while_two_nodes_hold_one_set() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let groups = [group_of(&scene.names, Count::any(), false, false)?, group_of(&scene.names, Count::any(), false, true)?];
        let versions = grouped(&scene, &groups).await?;
        let (x, y) = (scene.member().await?, scene.member().await?);
        let first = scene.begun(1, &[&x, &y]).await?;
        let second = scene.begun(1, &[&x, &y]).await?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        println!("[correct_i2] nodes {first} and {second} hold the set x, y; the move to the version that refuses duplicate nodes is blocked by {named:?}");
        denied(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "a wall that holds one set in two nodes moves to the version that refuses duplicate nodes")
            .map_err(|failure| format!("{failure}; the same `blockers` reads each node alone (finding 2)"))
    })
}

#[test]
fn enforced_i2_a_refused_move_has_its_code_the_wall_keeps_its_version_and_one_function_judges_every_move() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        let _unit = scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?;
        let done = refused(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "version 4 drops s2")?;
        denied(scene.writer.apply(scene.starts(&crate::scene::started(nth(&versions, 4)?)?.stating(text(scene.names.state, "open")?))?).await, cause(Rule::UnitOfNoKindInForce), "a start under the version the refused move named")?;
        ok(scene.writer.apply(scene.starts(&crate::scene::started(nth(&versions, 2)?)?.stating(text(scene.names.state, "open")?))?).await, "a start under the version the wall still holds")?;
        // A kind of another class under the name cannot be declared by the project, so no act of it can be carried by a move; the wall keeps its version.
        let changed = Shelf::<unit::transactions::Transaction>::of(scene.pwriter.wall()).declared(STAGE, unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Fact], &[]).map_err(shown)?).map_err(shown)?.1;
        let rows_before = scene.fact_rows(&scene.writer).await?;
        denied(scene.pwriter.apply(scene.declaring(&changed)?).await, cause(Rule::ClassChanged), "the project declares a kind of another class under the name")?;
        let rows_after = scene.fact_rows(&scene.writer).await?;
        if rows_before != rows_after {
            return Err(String::from("the wall's rows changed after the project refused a kind of another class"));
        }
        ok(scene.writer.apply(scene.starts(&crate::scene::started(nth(&versions, 2)?)?.stating(text(scene.names.state, "open")?))?).await, "a start under version 2 after the refusal: the wall's version is unchanged")?;
        println!("[enforced_i2] JG1259 recorded in transaction {}", done.transaction());
        Ok(())
    })
}

#[test]
fn atomic_i2_a_blocked_move_writes_none_of_its_seven_facts_and_a_move_no_unit_blocks_writes_all_seven() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        let _unit = scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?;
        let before = (image(&scene.lane.walls, &scene.writer).await?, scene.fact_rows(&scene.writer).await?);
        denied(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "a blocked move")?;
        let after = (image(&scene.lane.walls, &scene.writer).await?, scene.fact_rows(&scene.writer).await?);
        let unchanged = before.0.units == after.0.units && before.0.versions == after.0.versions && before.0.facts == after.0.facts && before.1 == after.1;
        scene.take(nth(&versions, 5)?).await?;
        let taken = scene.fact_rows(&scene.writer).await?.len();
        println!("[atomic_i2] action fact rows {} before and {} after the blocked move; {} after the move to 5, seven more (the six facts of the version and the declaring act)", before.1.len(), after.1.len(), taken);
        if unchanged && taken == before.1.len().saturating_add(7) { Ok(()) } else { Err(format!("rows {} then {} then {taken}", before.1.len(), after.1.len())) }
    })
}

#[test]
fn isolated_i2_the_units_of_another_wall_never_block_a_move_and_each_wall_is_named_its_own_blockers() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let other = scene.sibling().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        other.take(nth(&versions, 2)?).await?;
        let mut theirs = Vec::new();
        for _each in 0..2 {
            theirs.push(other.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?.unit());
        }
        let blocked_here = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 4)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let blocked_there = other.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 4)?)?, base::id::issue(), 0).await.map_err(shown)?;
        ok(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, "the wall with no unit in s2 moves to version 4 while the other wall's units are in it")?;
        denied(other.writer.apply(other.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "the other wall, whose units are in s2")?;
        println!("[isolated_i2] blockers named for the first wall: {}; for the second: {}", blocked_here.len(), blocked_there.len());
        if blocked_here.is_empty() && blocked_there == sorted(theirs) { Ok(()) } else { Err(format!("first wall {blocked_here:?}, second wall {blocked_there:?}")) }
    })
}

#[test]
fn concurrent_i2_a_move_and_a_step_into_the_state_it_drops_race_in_twenty_rounds_each_get_one_outcome_and_never_both() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let (mut moved_first, mut stepped_first) = (0_usize, 0_usize);
        for round in 0..20_usize {
            let name = format!("race{round}");
            let names = &scene.names;
            let versions = declared_versions_of(&scene, &name, &[staged(names, &["open", "closed", "s2"])?, staged(names, &["open", "closed"])?]).await?;
            scene.take(nth(&versions, 1)?).await?;
            let unit = scene.stood(nth(&versions, 1)?, &["open", "closed"]).await?;
            let barrier = Arc::new(Barrier::new(2));
            let mover = {
                let (scene, barrier, versions) = (Arc::clone(&scene), Arc::clone(&barrier), versions.clone());
                tokio::spawn(async move {
                    let command = scene.moving(nth(&versions, 2)?)?;
                    let _wait = barrier.wait().await;
                    scene.writer.apply(command).await.map_err(shown)
                })
            };
            let stepper = {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                tokio::spawn(async move {
                    let command = scene.stepping(unit.unit(), "s2")?;
                    let _wait = barrier.wait().await;
                    scene.writer.apply(command).await.map_err(shown)
                })
            };
            let (move_got, step_got) = (mover.await.map_err(shown)??, stepper.await.map_err(shown)??);
            let (move_done, step_done) = (matches!(move_got, Outcome::Applied(_)), matches!(step_got, Outcome::Applied(_)));
            match (move_done, step_done) {
                (true, false) => moved_first = moved_first.saturating_add(1),
                (false, true) => stepped_first = stepped_first.saturating_add(1),
                (true, true) | (false, false) => return Err(format!("round {round}: the move got {move_got:?} and the step got {step_got:?}")),
            }
        }
        println!("[concurrent_i2] 20 rounds of a move and a step: the move won {moved_first}, the step won {stepped_first}, never both and never neither");
        Ok(())
    })
}

#[test]
fn audited_i2_a_refused_move_names_its_agent_its_code_and_its_reason() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        let _unit = scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?;
        let no = refused(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "version 4 drops s2")?;
        let yes = applied(scene.writer.apply(scene.moving(nth(&versions, 5)?)?).await, "version 5 names s2")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == no.transaction()).ok_or("the refusal has no transaction row")?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(held) => Some(held),
            transaction::outcome::Outcome::Applied => None,
        };
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        for tx in [no.transaction(), yes.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or("the act names no trigger")?;
            if named.agent() != scene.world.agent {
                return Err(String::from("an act names another agent than the one that proved it"));
            }
        }
        println!("[audited_i2] the refused move is a transaction row with its reason {:?} and cause {:?}; its agent is named through its trigger", header.reason(), recorded.clone().map(|held| held.code()));
        if recorded == Some(cause(Rule::MoveBreaksUnit)) { Ok(()) } else { Err(String::from("the recorded cause is not the kind's own")) }
    })
}

#[test]
fn compile_proof_i2_a_wall_holds_kinds_only_by_a_move_and_a_rule_match_names_every_cause() -> Result<(), String> {
    crate::programs::all(
        "i2",
        &[
            ("own", "rule-match-leaves-a-cause-out.rs"),
            ("own", "rule-match-names-every-cause-compiles.rs"),
            ("own", "wall-kinds-made-by-its-fields.rs"),
            ("own", "wall-kinds-grown-by-a-move-compiles.rs"),
            ("own", "blockers-are-asked-of-the-writer-compiles.rs"),
            ("own", "a-move-takes-a-version-not-a-text.rs"),
        ],
    )
}

#[test]
fn load_i2_twenty_thousand_units_in_s2_block_a_move_and_the_refusal_and_the_skip_are_timed() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let versions = five(&scene).await?;
        scene.take(nth(&versions, 2)?).await?;
        let mut units = Vec::new();
        for _act in 0..120_usize {
            let mut command = scene.world.command("starts units", Vec::new())?;
            for _unit in 0..166_usize {
                let start = crate::scene::started(nth(&versions, 2)?)?.stating(text(scene.names.state, "open")?);
                units.push(start.unit());
                command = command.starting(start);
            }
            ok(scene.writer.apply(command).await, "an act of starts")?;
        }
        for state in ["closed", "s2"] {
            for chunk in units.chunks(200) {
                let mut command = scene.world.command("steps units", Vec::new())?;
                for unit in chunk {
                    command = command.changing(Changing::new(*unit).stating(text(scene.names.state, state)?));
                }
                ok(scene.writer.apply(command).await, "an act of steps")?;
            }
        }
        let began = Instant::now();
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 4)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let naming = began.elapsed().as_millis();
        let began = Instant::now();
        denied(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, cause(Rule::MoveBreaksUnit), "version 4 over 19,920 units in s2")?;
        let refusing = began.elapsed().as_millis();
        let began = Instant::now();
        ok(scene.writer.apply(scene.moving(nth(&versions, 5)?)?).await, "version 5 over the same units")?;
        let skipping = began.elapsed().as_millis();
        println!("[load_i2] {} units in s2: the writer names {} blockers in {naming} ms; the refused move took {refusing} ms; the skip to version 5 took {skipping} ms", units.len(), named.len());
        println!("[load_i2] local figure only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        if named.len() == units.len() { Ok(()) } else { Err(format!("{} blockers of {} units", named.len(), units.len())) }
    })
}

#[test]
fn private_i2_a_refused_move_names_ids_and_no_value_and_a_fact_its_kind_marks_sensitive_is_stored_as_ciphertext() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let marked = |states: &[&str]| staged(&scene.names, states).and_then(|body| body.with(scene.names.account, Sensitivity::Sensitive).map_err(shown));
        let versions = declared_versions_of(&scene, STAGE, &[marked(&["open", "closed", "s2"])?, marked(&["open", "closed"])?]).await?;
        scene.take(nth(&versions, 1)?).await?;
        let start = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "secret name")?);
        ok(scene.writer.apply(scene.starts(&start)?).await, "a unit states a sensitive fact")?;
        ok(scene.writer.apply(scene.stepping(start.unit(), "closed")?).await, "closed")?;
        ok(scene.writer.apply(scene.stepping(start.unit(), "s2")?).await, "s2")?;
        let before = record_of(&scene).await?;
        let done = refused(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "version 2 drops s2")?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let after = record_of(&scene).await?;
        let leaked = format!("{done:?} {named:?}").contains("secret name") || after.iter().filter(|row| !before.contains(row)).any(|row| row.contains("secret name"));
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let plain = facts.iter().any(|row| row.unit() == start.unit() && row.attribute() == scene.names.account && row.value().encode() == b"secret name");
        println!("[private_i2] the refusal and the blockers named hold the secret: {leaked}; the blocking unit's sensitive fact is stored as the plain text: {plain}");
        if leaked {
            return Err(String::from("a refusal or a blocker list holds a value"));
        }
        if plain { Err(String::from("the fact its kind marks Sensitive is stored as the plain text: no ciphertext (design.md section 10); the refusal and the blocker list name ids only")) } else { Ok(()) }
    })
}

/// A version that adopts an ignoring-case comparison is refused while two units already hold a value that differs only in case,
/// naming both (design.md 4.3, 4.7; founder-rulings.md, 2026-11-29, "B").
#[test]
fn correct_i2_a_version_adopting_ignoring_case_is_refused_while_two_units_hold_one_value() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = declared_versions_of(&scene, "adopted_note", &[
            crate::fixture::accounted(&scene.names, unit::unique::Comparison::exact())?,
            crate::fixture::accounted(&scene.names, unit::unique::Comparison::ignoring_case())?,
        ]).await?;
        scene.take(nth(&versions, 1)?).await?;
        let first = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "A-1")?);
        ok(scene.writer.apply(scene.starts(&first)?).await, "the first note under exact")?;
        let second = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "a-1")?);
        ok(scene.writer.apply(scene.starts(&second)?).await, "the second note under exact is no collision")?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        println!("[correct_i2] A-1 and a-1 under exact; the move to ignoring case is blocked by {named:?}");
        denied(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "a wall holding A-1 and a-1 moves to the version ignoring case")?;
        let want = sorted(vec![first.unit(), second.unit()]);
        if named == want { Ok(()) } else { Err(format!("the move named {named:?}, want {want:?}")) }
    })
}

/// Each version compares by the folding table it pins: two units that differ only in an accented letter are apart under the ASCII
/// table and one under the Latin-1 table, so the move between them is refused naming both (founder-rulings.md, 2026-11-29, "B").
#[test]
fn correct_i2_two_versions_with_different_tables_compare_by_their_own() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let versions = declared_versions_of(&scene, "tabled_note", &[
            crate::fixture::accounted(&scene.names, unit::unique::Comparison::IgnoringCase(unit::unique::FoldTable::Ascii))?,
            crate::fixture::accounted(&scene.names, unit::unique::Comparison::IgnoringCase(unit::unique::FoldTable::Latin1))?,
        ]).await?;
        scene.take(nth(&versions, 1)?).await?;
        let first = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "À")?);
        ok(scene.writer.apply(scene.starts(&first)?).await, "a note of À under the ASCII table")?;
        let second = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "à")?);
        ok(scene.writer.apply(scene.starts(&second)?).await, "a note of à under the ASCII table is no collision")?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        println!("[correct_i2] À and à under the ASCII table; the move to the Latin-1 table is blocked by {named:?}");
        denied(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "a wall holding À and à moves to the Latin-1 table")?;
        let want = sorted(vec![first.unit(), second.unit()]);
        if named == want { Ok(()) } else { Err(format!("the move named {named:?}, want {want:?}")) }
    })
}

/// The ignoring-case comparison replays its applied and refused acts the same (core-rules.md bar 2): a second unit of a value that
/// differs only in case is refused, and the replay of the same commands reaches the same outcomes and rows (founder-rulings.md,
/// 2026-11-29, "B").
#[test]
fn deterministic_i2_an_ignoring_case_comparison_replays_the_applied_and_refused_acts() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let exact = declared_versions_of(&scene, "exact_note", &[crate::fixture::accounted(&scene.names, unit::unique::Comparison::exact())?]).await?;
        let ignoring = declared_versions_of(&scene, "ignoring_note", &[crate::fixture::accounted(&scene.names, unit::unique::Comparison::ignoring_case())?]).await?;
        let (exact_one, ignoring_one) = (nth(&exact, 1)?, nth(&ignoring, 1)?);
        let start = |version: &Version<Entity>, value: &str| -> Result<Command, String> {
            let unit = crate::scene::started(version)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, value)?);
            scene.starts(&unit)
        };
        let list = vec![
            scene.setup()?.into(),
            scene.moving(exact_one)?,
            start(exact_one, "A-1")?,
            start(exact_one, "a-1")?,
            scene.moving(ignoring_one)?,
            start(ignoring_one, "A-1")?,
            start(ignoring_one, "a-1")?,
        ];
        let (ran, kept) = same_in_order(&scene, &list).await?;
        println!("[deterministic_i2] exact accepted A-1 and a-1, ignoring case refused the second: replayed {ran} acts, {kept} applied, 0 differences");
        if (ran, kept) == (8, 7) { Ok(()) } else { Err(format!("{ran} acts, {kept} applied")) }
    })
}

/// A version that newly marks a fact unique is refused while two units already hold one value of it, naming both: version 1 declares
/// the account fact and marks nothing unique, version 2 marks the fact unique (design.md 4.7; founder-rulings.md, 2026-11-29, "B";
/// defects.md rows 33 and 33a).
#[test]
fn correct_i2_a_move_that_newly_marks_a_fact_unique_is_refused_while_two_units_hold_one_value() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let plain = Entity::new(scene.names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(scene.names.account, Sensitivity::NotSensitive).map_err(shown)?;
        let unique = crate::fixture::accounted(&scene.names, unit::unique::Comparison::exact())?;
        let versions = declared_versions_of(&scene, "noted", &[plain, unique]).await?;
        scene.take(nth(&versions, 1)?).await?;
        let first = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "A-1")?);
        let second = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "A-1")?);
        ok(scene.writer.apply(scene.starts(&first)?).await, "the first note under a version that marks nothing unique")?;
        ok(scene.writer.apply(scene.starts(&second)?).await, "a second note of one value under a version that marks nothing unique")?;
        let named = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let done = refused(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, cause(Rule::MoveBreaksUnit), "a move to the version that newly marks the account unique while two units hold A-1")?;
        let code = done.cause().code();
        println!("[correct_i2] A-1 twice under a version with no unique mark; the move that marks it unique is refused {code}, naming {named:?}");
        let want = sorted(vec![first.unit(), second.unit()]);
        if code != "JG1259" {
            Err(format!("the refusal's code is {code}, want JG1259"))
        } else if named == want {
            Ok(())
        } else {
            Err(format!("the move named {named:?}, want {want:?}"))
        }
    })
}

/// The control of the case above: the same move applies when no two units hold one value of the newly unique fact (defects.md row 33a).
#[test]
fn correct_i2_a_move_that_newly_marks_a_fact_unique_applies_while_the_values_differ() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let plain = Entity::new(scene.names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(scene.names.account, Sensitivity::NotSensitive).map_err(shown)?;
        let unique = crate::fixture::accounted(&scene.names, unit::unique::Comparison::exact())?;
        let versions = declared_versions_of(&scene, "noted", &[plain, unique]).await?;
        scene.take(nth(&versions, 1)?).await?;
        let first = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "A-1")?);
        let second = crate::scene::started(nth(&versions, 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "A-2")?);
        ok(scene.writer.apply(scene.starts(&first)?).await, "the first note")?;
        ok(scene.writer.apply(scene.starts(&second)?).await, "a second note of another value")?;
        ok(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, "a move to the version that newly marks the account unique, with no two values alike")?;
        println!("[correct_i2] A-1 and A-2 under a version with no unique mark; the move that marks the fact unique applies");
        Ok(())
    })
}
