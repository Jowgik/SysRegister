//! Piece 1: a call of an operation kind and the facts of the node it begins. design.md 4.1: an operation has "typed parameters, a
//! required grant, and an expansion into operations of the level below"; 4.2: "the change set is the operation's own expansion and
//! the entry level and grant are checked against it"; 4.5: "An act needs the grant for the operation called. Grants at lower levels
//! are not implied and not required"; section 3: "a realized node has a state ... held in the node's version with its declared
//! facts". So a call of the kind `place`, whose steps are a Start and a Join and no State, begins its node stating the fact the
//! kind's Join names, from the call's argument, under the kind's grant alone; the fact is the kind's expansion and nothing a caller
//! wrote. A primitive act of no kind that begins a node stating a fact is decided as before: it needs State among its grants
//! (founder-rulings.md#identity-agent-permission). Each good case has its refusal beside it, checked by variant.

use crate::common::{Lane, applied, denied, image, ok, refused, rows, run, shown, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{GROUP, OPEN, PLACE, REASON, Scene};
use action::operation::Operation as Primitive;
use base::mark::Read;
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use node::refusal::Refusal as NodeRefusal;
use std::sync::Arc;
use tokio::sync::Barrier;

/// The refusal of a call that misses its kind's parameter.
fn missing() -> Cause {
    Cause::Kind(Rule::Unit(unit::refusal::Refusal::ArgumentMissing))
}

/// The refusal of an act whose agent holds no grant it needs.
fn not_granted() -> Cause {
    Cause::of_node(NodeRefusal::NotGranted)
}

/// A second lane over the same database and engine as `lane`.
fn same(lane: &Lane) -> Lane {
    Lane { walls: Arc::clone(&lane.walls), keys: Arc::clone(&lane.keys), url: lane.url.clone() }
}

#[test]
fn correct_e1_a_call_of_a_start_and_join_kind_begins_its_node_stating_the_fact_its_join_names_from_the_argument_and_a_call_that_misses_it_or_names_another_version_is_refused() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let call = scene.call()?;
        let node = scene.node_of(&call)?;
        let done = applied(scene.writer.apply(call).await, "a call of [Start, Join] whose Join states the node's state")?;
        let facts = scene.facts_of(node).await?;
        let under = scene.nodes().await?.iter().find(|row| row.id() == node).map(|row| row.under().name().to_owned());
        println!("[correct_e1] the call applied; its node {node} under {under:?} holds {facts:?}");
        let want = vec![(scene.world.attribute, OPEN.as_bytes().to_vec(), done.transaction())];
        if facts != want || under.as_deref() != Some(GROUP) {
            return Err(format!("the begun node holds {facts:?} under {under:?}, want {want:?} under {GROUP:?}"));
        }
        denied(scene.writer.apply(scene.call_at(1, &[])?).await, missing(), "a call that gives no argument for the Join's fact")?;
        denied(scene.writer.apply(scene.call_at(2, &Scene::opened(OPEN)?)?).await, Cause::Kind(Rule::OperationVersionNotInForce), "a call of a version the wall does not hold")?;
        println!("[correct_e1] no argument: {}; version 2: {}", missing().code(), Cause::Kind(Rule::OperationVersionNotInForce).code());
        Ok(())
    })
}

#[test]
fn enforced_e1_a_call_needs_its_kinds_grant_alone_and_no_state_grant_for_its_nodes_fact_while_a_primitive_begin_with_a_fact_needs_state() -> Result<(), String> {
    run(async {
        let lane = crate::common::lane().await?;
        // The agent holds Start, the kind's grant, and not State.
        let stateless = Scene::holding_on(same(&lane), &[Primitive::State]).await?;
        let _plain = applied(stateless.writer.apply(stateless.call()?).await, "a call by an agent holding Start and not State")?;
        let _signed = applied(stateless.writer.apply(Scene::delivered(&stateless.call()?)?).await, "the same call as a front delivers it, signed")?;
        let member = stateless.member_start()?;
        ok(stateless.writer.apply(stateless.starts(&member)?).await, "a primitive start by an agent holding Start")?;
        denied(stateless.writer.apply(stateless.begins(&member)?.0).await, not_granted(), "a primitive begin stating a node fact by an agent without State")?;
        // The agent holds every grant: the same primitive begin is applied.
        let granted = Scene::holding_on(same(&lane), &[]).await?;
        let held = granted.member_start()?;
        ok(granted.writer.apply(granted.starts(&held)?).await, "a primitive start")?;
        let _begun = applied(granted.writer.apply(granted.begins(&held)?.0).await, "a primitive begin stating a node fact by an agent holding Join and State")?;
        // The agent lacks the kind's own grant: the call is refused, whatever else it holds.
        let startless = Scene::holding_on(same(&lane), &[Primitive::Start]).await?;
        denied(startless.writer.apply(startless.call()?).await, not_granted(), "a call by an agent without the kind's grant, Start")?;
        println!("[enforced_e1] without State: the call applied twice (plain and signed), the primitive begin with a fact {}; with every grant: the primitive begin applied; without Start: the call {}", not_granted().code(), not_granted().code());
        Ok(())
    })
}

#[test]
fn atomic_e1_a_call_refused_before_or_after_its_expansion_writes_no_unit_no_node_and_no_node_fact() -> Result<(), String> {
    run(async {
        let lane = crate::common::lane().await?;
        let scene = Scene::holding_on(same(&lane), &[Primitive::Start]).await?;
        let (starts, facts) = (scene.start_rows().await?.len(), scene.node_facts().await?.len());
        // Refused at the gate, after the writer expanded it.
        let gated = scene.call()?;
        let gated_node = scene.node_of(&gated)?;
        denied(scene.writer.apply(gated).await, not_granted(), "a call by an agent without Start")?;
        // Refused at the expansion.
        let unexpanded = scene.call_at(1, &[])?;
        let unexpanded_node = scene.node_of(&unexpanded)?;
        denied(scene.writer.apply(unexpanded).await, missing(), "a call with no argument")?;
        let nodes = scene.nodes().await?;
        let written = [gated_node, unexpanded_node].iter().any(|node| nodes.iter().any(|row| row.id() == *node));
        let versions = (scene.node_versions(gated_node).await?, scene.node_versions(unexpanded_node).await?);
        let (starts_after, facts_after) = (scene.start_rows().await?.len(), scene.node_facts().await?.len());
        println!("[atomic_e1] start rows {starts} then {starts_after}; node fact rows {facts} then {facts_after}; a node of a refused call written: {written}; its versions {versions:?}");
        if starts == starts_after && facts == facts_after && !written && versions == ((None, None), (None, None)) { Ok(()) } else { Err(String::from("a refused call left a row of its unit or its node")) }
    })
}

#[test]
fn immutable_e1_the_rows_of_an_applied_call_stand_as_written_after_later_acts_and_each_later_call_adds_rows_of_its_own() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _first = applied(scene.writer.apply(scene.call()?).await, "the first call")?;
        let before = (image(&scene.lane.walls, &scene.writer).await?, scene.nodes().await?, scene.node_facts().await?);
        denied(scene.writer.apply(scene.call_at(1, &[])?).await, missing(), "a refused call")?;
        let second = scene.call()?;
        let second_node = scene.node_of(&second)?;
        let _second = applied(scene.writer.apply(second).await, "a second call")?;
        let after = (image(&scene.lane.walls, &scene.writer).await?, scene.nodes().await?, scene.node_facts().await?);
        let kept = before.0.units.iter().all(|row| after.0.units.contains(row))
            && before.0.versions.iter().all(|row| after.0.versions.contains(row))
            && before.0.facts.iter().all(|row| after.0.facts.contains(row))
            && before.1.iter().all(|row| after.1.contains(row))
            && before.2.iter().all(|row| after.2.contains(row));
        let added = after.2.iter().any(|row| row.node() == second_node) && after.0.units.len() > before.0.units.len();
        let found = scene.findings().await?;
        println!("[immutable_e1] every row of the first call kept: {kept}; the second call added its own unit and node fact: {added}; seal findings {found}");
        if kept && added && found == 0 { Ok(()) } else { Err(String::from("a row was changed or removed, the second call wrote none of its own, or the seal found a change")) }
    })
}

#[test]
fn deterministic_e1_the_calls_and_the_primitive_acts_replay_with_the_same_outcomes_and_rows_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let mut list = scene.making().await?;
        let member = scene.member_start()?;
        list.extend([scene.call()?, scene.call_at(1, &[])?, scene.starts(&member)?, scene.begins(&member)?.0]);
        let (ran, applied) = same_in_order(&scene, &list).await?;
        println!("[deterministic_e1] replayed {ran} acts, {applied} applied and {} refused, 0 differences in outcomes and rows", ran.saturating_sub(applied));
        if ran != 9 || applied != 8 {
            return Err(format!("{applied} of {ran} acts applied, want 8 of 9: the founding, the declaration, three moves, the call, the start and the primitive begin; the call with no argument refused"));
        }
        let other = Scene::bare().await?;
        let mut swapped = other.making().await?;
        swapped.push(other.call()?);
        // The move to `place` (index 3) after the call (index 4): the call then names a kind the wall does not hold.
        swapped_differs(&other, &swapped, 3, 4).await
    })
}

#[test]
fn ssot_e1_the_fact_a_call_states_of_the_node_it_begins_is_held_once_from_its_argument_and_the_nodes_current_row_is_its_last_version() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let call = scene.call()?;
        let node = scene.node_of(&call)?;
        let done = applied(scene.writer.apply(call).await, "a call")?;
        let stated = scene.facts_of(node).await?;
        let (last, current) = scene.node_versions(node).await?;
        let stored: Vec<engine::recorded::row::CommandRow<Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| String::from("the applied call has no stored command"))?;
        let command = row.command().map_err(shown)?;
        let argument = match command.call_made() { engine::command::Realized::Kind(made) => made.arguments().iter().find(|(name, _value)| name == "opened").map(|(_name, value)| value.encode()), engine::command::Realized::Generic => None };
        println!("[ssot_e1] the node holds {stated:?}; its last version {last:?}, its current row's {current:?}; the stored call's argument {argument:?}");
        let want = vec![(scene.world.attribute, OPEN.as_bytes().to_vec(), done.transaction())];
        if stated == want && last.is_some() && last == current && argument == Some(OPEN.as_bytes().to_vec()) { Ok(()) } else { Err(format!("node facts {stated:?}, last {last:?}, current {current:?}, argument {argument:?}")) }
    })
}

#[test]
fn connected_e1_the_unit_and_the_node_a_call_begins_are_of_its_own_transaction_and_a_node_begun_by_a_unit_the_wall_holds_not_is_refused() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let call = scene.call()?;
        let node = scene.node_of(&call)?;
        let done = applied(scene.writer.apply(call).await, "a call")?;
        let started = scene.start_rows().await?.iter().filter(|row| row.tx() == done.transaction()).count();
        let begun = scene.nodes().await?.iter().any(|row| row.id() == node);
        let fact_tx: Vec<_> = scene.node_facts().await?.iter().filter(|row| row.node() == node).map(node::FactRow::tx).collect();
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, done.transaction()).await?;
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let agent = held.iter().find(|each| each.id() == trigger).map(trigger::Trigger::agent);
        println!("[connected_e1] the call {} started {started} unit, began node {node} ({begun}) with its fact in {fact_tx:?}; its trigger names {agent:?}", done.transaction());
        if started != 1 || !begun || fact_tx != vec![done.transaction()] || agent != Some(scene.world.agent) {
            return Err(String::from("the unit or the node of the call is not of its transaction, or the trigger names another agent"));
        }
        let unheld = scene.member_start()?;
        denied(scene.writer.apply(scene.begins(&unheld)?.0).await, Cause::of_node(NodeRefusal::MemberUnknown), "a node begun by a unit the wall holds not")?;
        Ok(())
    })
}

#[test]
fn isolated_e1_two_walls_on_one_database_each_decide_a_call_from_the_kinds_they_hold_and_hold_no_node_of_the_other() -> Result<(), String> {
    run(async {
        let lane = crate::common::lane().await?;
        let first = Scene::holding_on(same(&lane), &[]).await?;
        let second = Scene::on(same(&lane), &[]).await?;
        ok(second.writer.apply(second.world.bootstrap()?).await, "the second wall declares its attribute")?;
        let call = first.call()?;
        let node = first.node_of(&call)?;
        let _on_first = applied(first.writer.apply(call).await, "the first wall holds `place`")?;
        denied(second.writer.apply(second.call()?).await, Cause::Kind(Rule::OperationNotHeld), "the second wall holds no `place`")?;
        let theirs = second.nodes().await?;
        let foreign = theirs.iter().any(|row| row.wall() != second.writer.wall() || row.id() == node);
        let facts = second.node_facts().await?.iter().any(|row| row.wall() != second.writer.wall() || row.node() == node);
        println!("[isolated_e1] the second wall holds {} node rows; one of another wall or the first wall's node: {foreign}; a node fact of another wall: {facts}", theirs.len());
        if foreign || facts { Err(String::from("a wall holds a node row of another wall")) } else { Ok(()) }
    })
}

#[test]
fn concurrent_e1_racing_calls_each_get_one_outcome_and_each_applied_call_begins_one_node_stating_its_fact() -> Result<(), String> {
    run(async {
        const ROUNDS: usize = 20;
        let scene = Arc::new(Scene::new().await?);
        let (mut good, mut bad, mut nodes) = (0_usize, 0_usize, Vec::new());
        for round in 1..=ROUNDS {
            let barrier = Arc::new(Barrier::new(4));
            let mut callers = Vec::new();
            for caller in 0..4_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let call = if caller < 2 { scene.call()? } else { scene.call_at(1, &[])? };
                    let node = scene.node_of(&call)?;
                    let _wait = barrier.wait().await;
                    Ok::<_, String>((caller, node, scene.writer.apply(call).await))
                }));
            }
            for caller in callers {
                let (who, node, outcome) = caller.await.map_err(shown)??;
                match (who < 2, outcome) {
                    (true, Ok(Outcome::Applied(_done))) => {
                        good = good.saturating_add(1);
                        nodes.push(node);
                    }
                    (false, Ok(Outcome::Refused(done))) if done.cause() == missing() => bad = bad.saturating_add(1),
                    (false, Ok(Outcome::Repeated(done))) if done.cause() == missing() => bad = bad.saturating_add(1),
                    (_good, other) => return Err(format!("round {round}: caller {who} got {other:?}")),
                }
            }
        }
        let facts = scene.node_facts().await?;
        let stated = nodes.iter().filter(|node| facts.iter().filter(|row| row.node() == **node).count() == 1).count();
        println!("[concurrent_e1] {ROUNDS} rounds of four callers behind a barrier: {good} calls applied, {bad} refused {}, {stated} of the applied calls' nodes hold exactly one fact", missing().code());
        let want = ROUNDS.saturating_mul(2);
        if good == want && bad == want && stated == want { Ok(()) } else { Err(format!("applied {good}, refused {bad}, nodes with one fact {stated}, want {want} each")) }
    })
}

#[test]
fn audited_e1_a_refused_and_an_applied_call_each_name_their_agent_their_reason_and_the_refusal_its_code_and_the_stored_call_names_the_kind() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let done = refused(scene.writer.apply(scene.call_at(1, &[])?).await, missing(), "a call with no argument")?;
        let good = applied(scene.writer.apply(scene.call()?).await, "a call")?;
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or("the refusal has no transaction row")?;
        let applied_header = headers.iter().find(|each| each.id() == good.transaction()).ok_or("the call has no transaction row")?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause.code()),
            transaction::outcome::Outcome::Applied => None,
        };
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let mut agents = Vec::new();
        for tx in [done.transaction(), good.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            agents.push(held.iter().find(|each| each.id() == trigger).map(trigger::Trigger::agent));
        }
        let stored: Vec<engine::recorded::row::CommandRow<Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == good.transaction()).ok_or_else(|| String::from("the applied call has no stored command"))?;
        let command = row.command().map_err(shown)?;
        let kind = command.call_made().map(|made| (made.name().to_owned(), made.version()));
        println!("[audited_e1] the refusal: reason {:?}, cause {recorded:?}; the call: reason {:?}; agents {agents:?}; the stored call names {kind:?}", header.reason(), applied_header.reason());
        let named = agents.iter().all(|agent| *agent == Some(scene.world.agent));
        if recorded == Some(missing().code()) && header.reason() == REASON && applied_header.reason() == REASON && named && kind == engine::command::Realized::Kind((PLACE.to_owned(), 1)) {
            Ok(())
        } else {
            Err(String::from("an act does not name its cause, its reason, its agent or its kind"))
        }
    })
}
