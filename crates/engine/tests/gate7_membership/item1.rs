//! Item 1: a node's state and declared facts are held in its version and change by State and Retract (design-gates.md, gate 7,
//! Membership; design.md section 3 and 4.8: "a realized node has a state"; memberships are never part of a node's version). The kind:
//! node states `open` and `closed`, the node facts `label` and `limit`; a wall fact `extra` the kind does not describe.

use crate::checks::{Audit, audit, imaged, kept, node_rows_equal, one_wins, replays, together};
use crate::common::{Lane, World, lane, rows, run};
use crate::fixture::{Attrs, Scene, open_kind, sensitive_kind, text};
use base::fact::FactValue;
use base::mark::Read;
use node::link::Beginning;
use base::id as attribute;
use record::fact::Stance;
use std::time::Instant;
use support::failure::Failure;

const UNCHANGED: &str = "JG512";

async fn scene(lane: &Lane) -> Result<Scene, Failure> {
    let world = World::generic();
    let attrs = Attrs::of(&world);
    Box::pin(Scene::open(lane, world, attrs.clone(), &[open_kind(&attrs, false, false)?], 1)).await
}

/// An open node with the label `x` and the limit 5, begun by one member.
async fn node_of(scene: &Scene) -> Result<Beginning, Failure> {
    let first = scene.started("a", 1).await?;
    let (begin, node) = scene.begins(1, "open", &[&first], Some(5), Some("x"))?;
    scene.applies(begin, "a node begins in open with a label and a limit").await?;
    Ok(node)
}

/// A refusal read by its code, as the caller was told it.
pub(crate) fn code_of(got: &Result<engine::outcome::Outcome, engine::refusal::Refusal>) -> String {
    match got {
        Ok(engine::outcome::Outcome::Refused(done)) => done.cause().code().to_owned(),
        Ok(engine::outcome::Outcome::Repeated(done)) => done.cause().code().to_owned(),
        Ok(other) => format!("{other:?}"),
        Err(failure) => format!("{failure:?}"),
    }
}

/// The act's outcome must be a refusal with exactly `code`.
pub(crate) async fn refused_with(scene: &Scene, command: engine::command::Command, code: &str, what: &str) -> Result<(), Failure> {
    let got = scene.apply(command).await;
    let told = code_of(&got);
    if told == code { Ok(()) } else { Err(Failure::unequal("the code of the refusal", code, &got).within(what)) }
}

/// The versions of `node` and the facts each holds, as the rows say: (version, fact attribute, asserted).
async fn held(lane: &Lane, scene: &Scene, node: &Beginning) -> Result<(usize, Vec<(i64, uuid::Uuid, bool)>), Failure> {
    let versions: Vec<node::VersionRow<Read>> = rows(&lane.walls, &scene.writer, store::node::VersionColumn::Table).await?;
    let facts: Vec<node::FactRow<Read>> = rows(&lane.walls, &scene.writer, store::node::FactColumn::Table).await?;
    let count = versions.iter().filter(|row| row.node() == node.id()).count();
    let mut each: Vec<(i64, uuid::Uuid, bool)> = facts.iter().filter(|row| row.node() == node.id()).map(|row| (row.version(), row.fact().attribute(), matches!(row.stance(), Stance::Assert))).collect();
    each.sort();
    Ok((count, each))
}

#[test]
fn correct_a_node_holds_its_state_and_facts_in_its_version_and_a_change_is_a_new_version() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let a = scene.attrs.clone();
        let (count, facts) = held(&lane, &scene, &node).await?;
        let mut got: Vec<_> = facts.iter().filter(|each| each.0 == 1).map(|each| (each.1, each.2)).collect();
        let mut want = vec![(a.state, true), (a.label, true), (a.limit, true)];
        want.sort();
        got.sort();
        if count != 1 || got != want {
            return Err(Failure::unequal("the count of the node's versions, and the facts of version 1: its state, label and limit asserted", &(1, want), &(count, got)));
        }
        scene.applies(scene.moves_node(&node, "closed")?, "State: the node states closed").await?;
        scene.applies(scene.states(&node, a.label, text("x")?, Stance::Retract)?, "Retract: the node takes its label back").await?;
        let (count, facts) = held(&lane, &scene, &node).await?;
        let second: Vec<_> = facts.iter().filter(|each| each.0 == 2).map(|each| (each.1, each.2)).collect();
        let third: Vec<_> = facts.iter().filter(|each| each.0 == 3).map(|each| (each.1, each.2)).collect();
        if count != 3 || second != vec![(a.state, true)] || third != vec![(a.label, false)] {
            return Err(Failure::unequal("the count of the node's versions, the facts of version 2, a state, and of version 3, a retraction", &(3, [(a.state, true)], [(a.label, false)]), &(count, second, third)));
        }
        let member = scene.started("a", 1).await?;
        scene.applies(scene.joins(&member, &node)?, "a member joins").await?;
        let (after_join, _facts) = held(&lane, &scene, &node).await?;
        if after_join == 3 { Ok(()) } else { Err(Failure::unequal("the count of the node's versions after a join, which writes none", &3_i32, &after_join)) }
    })
}

#[test]
fn correct_a_node_state_the_kind_does_not_name_or_a_state_taken_away_is_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let first = scene.started("a", 1).await?;
        let (frozen, _unused) = scene.begins(1, "frozen", &[&first], None, None)?;
        refused_with(&scene, frozen, "JG1208", "a node begun in a state the kind does not name").await?;
        refused_with(&scene, scene.moves_node(&node, "frozen")?, "JG1208", "a node moved to a state the kind does not name").await?;
        refused_with(&scene, scene.states(&node, scene.attrs.state, text("open")?, Stance::Retract)?, "JG1263", "a node's state taken away").await?;
        scene.applies(scene.moves_node(&node, "closed")?, "a node moved to a state the kind names").await
    })
}

#[test]
fn correct_a_node_fact_the_kind_does_not_describe_is_refused_beside_one_it_describes() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        scene.applies(scene.states(&node, scene.attrs.label, text("y")?, Stance::Assert)?, "a fact the kind describes").await?;
        refused_with(&scene, scene.states(&node, scene.attrs.extra, text("z")?, Stance::Assert)?, "JG1205", "a fact the wall declares and the node kind does not describe").await
    })
}

#[test]
fn immutable_a_state_and_a_retraction_are_new_rows_and_no_row_of_a_node_changes() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let a = scene.attrs.clone();
        let steps = [
            scene.moves_node(&node, "closed")?,
            scene.states(&node, a.label, text("x")?, Stance::Retract)?,
            scene.states(&node, a.label, text("w")?, Stance::Assert)?,
            scene.moves_node(&node, "frozen")?,
        ];
        let mut before = imaged(&lane, &scene).await?;
        for (place, command) in steps.into_iter().enumerate() {
            let _outcome = scene.apply(command).await?;
            let after = imaged(&lane, &scene).await?;
            kept(&before, &after).map_err(|failure| failure.within(&place))?;
            before = after;
        }
        let (count, _facts) = held(&lane, &scene, &node).await?;
        if count == 4 { Ok(()) } else { Err(Failure::unequal("the count of the node's versions after three changes", &4_i32, &count)) }
    })
}

#[test]
fn deterministic_the_versions_of_a_node_replay_to_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let a = scene.attrs.clone();
        scene.applies(scene.moves_node(&node, "closed")?, "closes").await?;
        refused_with(&scene, scene.moves_node(&node, "frozen")?, "JG1208", "frozen is refused").await?;
        scene.applies(scene.states(&node, a.label, text("x")?, Stance::Retract)?, "retracts the label").await?;
        scene.applies(scene.states(&node, a.label, text("x")?, Stance::Assert)?, "states the label again").await?;
        let held = scene.log.lock()?.len();
        replays(&lane, &scene, (held.checked_sub(2).ok_or_else(|| Failure::overflow("the place of the act before the last"))?, held.checked_sub(1).ok_or_else(|| Failure::overflow("the place of the last act"))?)).await
    })
}

#[test]
fn ssot_the_current_row_and_the_state_are_what_the_versions_rebuild() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        scene.applies(scene.moves_node(&node, "closed")?, "closes").await?;
        let versions: Vec<node::VersionRow<Read>> = rows(&lane.walls, &scene.writer, store::node::VersionColumn::Table).await?;
        let currents: Vec<node::Current<Read>> = rows(&lane.walls, &scene.writer, store::node::CurrentColumn::Table).await?;
        let mut mine: Vec<&node::VersionRow<Read>> = versions.iter().filter(|row| row.node() == node.id()).collect();
        mine.sort_by_key(|row| row.version());
        let last = mine.last().ok_or_else(|| Failure::missing("version of the node", &node.id()))?;
        let current = currents.iter().filter(|row| row.node() == node.id()).max_by_key(|row| row.version()).ok_or_else(|| Failure::missing("current row of the node", &node.id()))?;
        if !current.is_of(*last) {
            return Err(Failure::unequal("the current row of the node, of its last version", last, current));
        }
        let (_count, facts) = held(&lane, &scene, &node).await?;
        let state = facts.iter().filter(|each| each.1 == scene.attrs.state && each.2).max().ok_or_else(|| Failure::missing("state fact of the node", &facts))?;
        if state.0 != 2 {
            return Err(Failure::unequal("the version of the last state the versions rebuild, the move to closed", &2, &state.0));
        }
        refused_with(&scene, scene.moves_node(&node, "closed")?, UNCHANGED, "the writer's memory agrees with the rows: closed again changes nothing").await?;
        scene.applies(scene.moves_node(&node, "open")?, "the writer's memory agrees with the rows: open is a change").await
    })
}

#[test]
fn connected_a_fact_of_a_node_that_is_not_held_and_a_node_of_no_declared_kind_are_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let other = scene.started("a", 1).await?;
        let (_begin, nowhere) = scene.begins(1, "open", &[&other], None, None)?;
        refused_with(&scene, scene.states(&nowhere, scene.attrs.label, text("x")?, Stance::Assert)?, "JG1023", "a fact of a node no act began").await?;
        let versions: Vec<node::VersionRow<Read>> = rows(&lane.walls, &scene.writer, store::node::VersionColumn::Table).await?;
        let headers: Vec<transaction::Header<engine::cause::Cause, Read>> = rows(&lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let mine: Vec<&node::VersionRow<Read>> = versions.iter().filter(|row| row.node() == node.id()).collect();
        if mine.is_empty() || !mine.iter().all(|row| headers.iter().any(|header| header.id() == row.tx())) {
            return Err(Failure::unequal("the versions of the node", "one or more, each naming a transaction of the wall", &mine));
        }
        let (fresh, _unused) = scene.begins(7, "open", &[&other], None, None)?;
        refused_with(&scene, fresh, "JG1253", "a node begun under a version of its kind the wall does not hold").await
    })
}

#[test]
fn enforced_a_node_fact_of_no_declared_attribute_or_over_its_limits_is_refused_with_its_code() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let node = node_of(&one).await?;
        refused_with(&one, one.states(&node, attribute::issue(), text("e")?, Stance::Assert)?, "JG056", "an attribute the wall does not declare").await?;
        refused_with(&one, one.states(&node, one.attrs.limit, FactValue::number(2_000_000), Stance::Assert)?, "JG083", "a value over the limits of its attribute").await?;
        one.applies(one.states(&node, one.attrs.limit, FactValue::number(7), Stance::Assert)?, "a value inside the limits").await?;
        refused_with(&two, two.states(&node, two.attrs.label, text("x")?, Stance::Assert)?, "JG1023", "another wall's act names the node").await
    })
}

#[test]
fn atomic_an_act_that_states_a_good_fact_and_a_bad_state_writes_neither() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let before = imaged(&lane, &scene).await?;
        let command = scene.world.command("states two facts", Vec::new())?.changing(
            engine::command::Changing::node(node.id())
                .stating(engine::command::FactAsk::new(scene.attrs.label, text("y")?, Stance::Assert))
                .stating(engine::command::FactAsk::new(scene.attrs.state, text("frozen")?, Stance::Assert)),
        );
        refused_with(&scene, command, "JG1208", "a good label and a state the kind does not name").await?;
        let after = imaged(&lane, &scene).await?;
        node_rows_equal(&before, &after)
    })
}

#[test]
fn isolated_a_node_fact_of_one_wall_changes_no_row_of_another_wall() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let (first, second) = (node_of(&one).await?, node_of(&two).await?);
        let before = imaged(&lane, &two).await?;
        one.applies(one.moves_node(&first, "closed")?, "the first wall's node closes").await?;
        let after = imaged(&lane, &two).await?;
        kept(&before, &after)?;
        if before.node_versions == after.node_versions && before.node_facts == after.node_facts && before.node_current == after.node_current {
            two.applies(two.moves_node(&second, "closed")?, "the second wall's node is its own").await
        } else {
            Err(Failure::unequal("the other wall's rows after one wall's node change", &before, &after))
        }
    })
}

#[test]
fn concurrent_two_states_of_one_node_to_one_value_give_one_winner_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        for round in 1..=20_usize {
            let node = node_of(&scene).await?;
            let got = together(&scene.writer, scene.moves_node(&node, "closed")?, scene.moves_node(&node, "closed")?).await?;
            one_wins(&got, UNCHANGED).map_err(|failure| failure.within(&round))?;
            let (count, _facts) = held(&lane, &scene, &node).await?;
            if count != 2 {
                return Err(Failure::unequal("the count of the node's versions, the begin and the one move", &2, &count).within(&round));
            }
        }
        Ok(())
    })
}

#[test]
fn audited_a_state_a_retraction_and_a_refusal_name_their_agent_reason_and_cause() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        scene.applies(scene.moves_node(&node, "closed")?, "closes").await?;
        scene.applies(scene.states(&node, scene.attrs.label, text("x")?, Stance::Retract)?, "retracts").await?;
        refused_with(&scene, scene.moves_node(&node, "frozen")?, "JG1208", "refused").await?;
        let found = audit(&lane, &scene.writer).await?;
        let acts: Vec<&Audit> = found.iter().filter(|each| each.reason == "states a fact of a node").collect();
        let named = acts.iter().all(|each| each.agent == scene.world.agent && !each.action.is_nil());
        let refused = acts.iter().filter(|each| each.refusal == Some("JG1208")).count();
        if acts.len() == 3 && refused == 1 && named { Ok(()) } else { Err(Failure::unequal("the audit of the acts", "three acts of the agent, one refused JG1208", &acts)) }
    })
}

#[test]
fn private_a_node_fact_the_kind_marks_sensitive_is_not_stored_as_plaintext() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let world = World::generic();
        let attrs = Attrs::of(&world);
        let scene = Box::pin(Scene::open(&lane, world, attrs.clone(), &[sensitive_kind(&attrs)?], 1)).await?;
        let first = scene.started("a", 1).await?;
        let (begin, node) = scene.begins(1, "open", &[&first], None, None)?;
        scene.applies(begin, "a node begins").await?;
        let secret = "secret-value-4242";
        scene.applies(scene.states(&node, attrs.extra, text(secret)?, Stance::Assert)?, "the node states its sensitive fact").await?;
        let image = imaged(&lane, &scene).await?;
        let plain = image.node_facts.iter().any(|row| row.contains("115, 101, 99, 114, 101, 116") || row.contains(secret));
        if plain { Err(Failure::standing("sensitive node facts stored as plaintext bytes in node_facts", &[secret])) } else { Ok(()) }
    })
}

#[test]
fn load_a_node_state_change_as_the_node_holds_more_versions() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let node = node_of(&scene).await?;
        let mut figures = Vec::new();
        for change in 1..=200_usize {
            let to = if change % 2 == 1 { "closed" } else { "open" };
            let begun = Instant::now();
            scene.applies(scene.moves_node(&node, to)?, "a state change").await?;
            if [1, 50, 100, 200].contains(&change) {
                figures.push((change, begun.elapsed().as_millis()));
            }
        }
        support::say!("load figures, a node state change at version N (versions, milliseconds): {figures:?}");
        Ok(())
    })
}
