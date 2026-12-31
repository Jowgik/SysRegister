//! The writer expands an operation kind whose steps vary with what a call gives (ADR 0018): a list, an optional parameter and a nested
//! call become one act's primitives, held to the grant of each, to the act's ceiling and to every called kind's time guards, and replay
//! to the same rows. The grammar itself, with no database, is `crates/unit/tests/variable_operations.rs`. Every check runs against the
//! Postgres `DATABASE_URL` names, each in a database of its own. No assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod scene;

use action::node::Used;
use action::operation::{Called, Operation as Primitive};
use engine::cause::Cause;
use engine::command::{Command, Realized, Unparsed, Written};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::writer::Clock;
use fixture::image::image;
use fixture::lane::{act_node, grant_node, not_granted, recorded, start_rows};
use fixture::outcome::{applied, denied, ok, run};
use fixture::world::AGENT;
use operators::refusal::Refusal as OperatorRefusal;
use scene::{Scene, lines, noted, once_before, one, passing};
use std::collections::BTreeSet;
use support::failure::Failure;
use transaction::refusal::Refusal as TransactionRefusal;
use unit::refusal::Refusal;

/// The cause a kind's own refusal is.
fn caused(refusal: Refusal) -> Cause {
    Cause::Kind(Rule::Unit(refusal))
}

/// The grant nodes of `operations` on the scene's wall, as an act node records them.
async fn used(scene: &Scene, operations: &[Primitive]) -> Result<Used, Failure> {
    let mut grants = BTreeSet::new();
    for operation in operations {
        let _new = grants.insert(grant_node(&scene.lane.walls, &scene.writer, operation.clone()).await?.id());
    }
    Ok(Used::Grants(grants))
}

#[test]
fn correct_a_list_of_nested_calls_starts_one_unit_an_item_in_one_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::holding().await?;
        for count in [1_usize, 3] {
            let before = start_rows(&scene.lane.walls, &scene.writer).await?.len();
            let done = applied(scene.writer.apply(scene.tags(count, None)?).await, "a list of titles")?;
            let after = start_rows(&scene.lane.walls, &scene.writer).await?;
            let made = after.iter().filter(|row| row.tx() == done.transaction() && row.under().name() == AGENT).count();
            if made != count || after.len().checked_sub(before) != Some(count) {
                return Err(Failure::unequal("the units the act started, and the units the wall held before and after", &(count, before), &(made, before, after.len())));
            }
        }
        Ok(())
    })
}

#[test]
fn enforced_a_call_needs_the_grant_of_each_primitive_it_runs_and_no_grant_stands_in_for_another() -> Result<(), Failure> {
    run(async {
        let scene = Scene::holding().await?;
        // The first agent holds every grant: the act that states the tag records Start and State, the one that states none Start alone.
        let unit = scene.world.starting()?;
        ok(scene.writer.apply(scene.world.starts(&unit)?).await, "start the unit the tag is stated of")?;
        for (tag, operations) in [(None, vec![Primitive::Start]), (Some(unit.unit()), vec![Primitive::Start, Primitive::State])] {
            let done = applied(scene.writer.apply(scene.tags(2, tag)?).await, "the first agent calls")?;
            let node = act_node(&scene.lane.walls, &scene.writer, done.transaction()).await?;
            let want = used(&scene, &operations).await?;
            if node.called() != Called::One(Primitive::Start) || node.used() != want {
                return Err(Failure::unequal("the call and the grants the act node records", &(Called::<Cause>::One(Primitive::Start), &want), &node).within(&operations));
            }
        }
        // An agent that holds Start alone may call when only Start runs, and is refused whole when State runs beside it.
        let starter = scene.world.starting()?;
        ok(scene.writer.apply(scene.world.starts(&starter)?).await, "start the agent")?;
        let start_grant = grant_node(&scene.lane.walls, &scene.writer, Primitive::Start).await?;
        ok(scene.writer.apply(scene.world.command("grants start", Vec::new())?.joining(&starter, &start_grant)).await, "grant start")?;
        let acting = scene.world.as_agent(&scene.writer, starter.unit()).await?;
        ok(scene.writer.apply(Scene::tags_of(&acting, 2, None)?).await, "only starts run")?;
        let held = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        denied(scene.writer.apply(Scene::tags_of(&acting, 2, Some(unit.unit()))?).await, &not_granted(), "State runs beside Start")?;
        let after = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        if after == held { Ok(()) } else { Err(Failure::unequal("the units the wall holds after the refused act", &held, &after)) }
    })
}

#[test]
fn atomic_an_expansion_at_the_ceiling_applies_and_one_over_it_is_refused_whole_with_the_acts_code() -> Result<(), Failure> {
    run(async {
        let scene = Scene::holding().await?;
        ok(scene.writer.apply(scene.tags(500, None)?).await, "500 starts of one fact each fit one act")?;
        let held = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        let over = caused(Refusal::Transaction(TransactionRefusal::FactsOverCeiling));
        if over.code() != TransactionRefusal::FactsOverCeiling.code() {
            return Err(Failure::unequal("the code the refusal shows, the act's own", TransactionRefusal::FactsOverCeiling.code(), over.code()));
        }
        denied(scene.writer.apply(scene.tags(501, None)?).await, &over, "501 facts")?;
        let after = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        if after == held { Ok(()) } else { Err(Failure::unequal("the units the wall holds after the refused act", &held, &after)) }
    })
}

#[test]
fn enforced_a_called_kind_comes_first_and_a_version_that_closes_a_cycle_is_refused_at_declaration() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let attribute = scene.world.attribute;
        let (first, second) = (scene.version("one", one(attribute)?)?, scene.version("lines", lines("one", attribute)?)?);
        denied(scene.project_applies(&second).await?, &caused(Refusal::CalledNotHeld), "the kind that calls before the kind called")?;
        ok(scene.project_applies(&first).await?, "the called kind")?;
        ok(scene.project_applies(&second).await?, "then the kind that calls it")?;
        let above = scene.version("above", passing("one")?)?;
        ok(scene.project_applies(&above).await?, "a kind that passes its title on")?;
        let closing = scene.next_version(&first, passing("above")?)?;
        denied(scene.project_applies(&closing).await?, &caused(Refusal::CallCycle), "version 2 of the called kind calls the kind above it")
    })
}

#[test]
fn enforced_a_new_version_of_a_called_kind_that_no_longer_takes_what_its_callers_give_is_refused() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let attribute = scene.world.attribute;
        let first = scene.version("one", one(attribute)?)?;
        ok(scene.project_applies(&first).await?, "the called kind")?;
        ok(scene.project_applies(&scene.version("lines", lines("one", attribute)?)?).await?, "the kind that calls it")?;
        let asking_more = scene.next_version(&first, noted(attribute)?)?;
        denied(scene.project_applies(&asking_more).await?, &caused(Refusal::ArgumentMissing), "a version that asks its caller one more argument")
    })
}

#[test]
fn enforced_a_called_kinds_time_guard_holds_the_call_that_reaches_it_and_no_other() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let attribute = scene.world.attribute;
        // The called kind may run only before the first microsecond past 1970, so any call that reaches it is refused.
        scene.hold("one", once_before(attribute, 1)?).await?;
        scene.hold("lines", lines("one", attribute)?).await?;
        let unit = scene.world.starting()?;
        ok(scene.writer.apply(scene.world.starts(&unit)?).await, "start the unit the tag is stated of")?;
        denied(scene.writer.apply(scene.tags(1, None)?).await, &caused(Refusal::Operator(OperatorRefusal::MustBeLess)), "the call reaches the guarded kind")?;
        ok(scene.writer.apply(scene.tags(0, Some(unit.unit()))?).await, "an empty list reaches it never")
    })
}

#[test]
fn deterministic_the_calls_replay_from_their_stored_arguments_to_the_same_rows() -> Result<(), Failure> {
    run(async {
        let scene = Scene::holding().await?;
        let unit = scene.world.starting()?;
        let list = [scene.world.starts(&unit)?, scene.tags(3, None)?, scene.tags(2, Some(unit.unit()))?, scene.tags(501, None)?];
        for command in &list {
            // The stored form gives the whole command back: the same hash, and the same call with every item of its lists.
            let back = Command::decode(&command.encode()?)?;
            if back.hash()? != command.hash()? || back.call_made() != command.call_made() {
                return Err(Failure::unequal("a command read back from its bytes", command, &back));
            }
        }
        let lists = match list.get(1).map(Command::call_made) {
            Some(Realized::Kind(made)) => made.lists().iter().map(|(name, items)| (name.clone(), items.len())).collect::<Vec<_>>(),
            Some(Realized::Generic) | None => return Err(Failure::missing("call of a kind in the second command", &list)),
        };
        if lists != vec![(String::from("lines"), 3)] {
            return Err(Failure::unequal("the lists the command holds, each with its count", &[("lines", 3)], &lists));
        }
        let mut outcomes = scene.outcomes()?;
        let mut all = scene.commands()?;
        for command in &list {
            outcomes.push(scene.writer.apply(command.clone()).await?);
        }
        all.extend(list);
        let by = recorded(&scene.lane.walls, &scene.writer).await?;
        let second = scene.lane.sharing().await?;
        let again = second.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut replayed: Vec<Outcome> = vec![scene.world.founded()?];
        for command in all {
            replayed.push(again.apply(command).await?);
        }
        if outcomes != replayed {
            return Err(Failure::unequal("the answers of the replay", &outcomes, &replayed));
        }
        let (first, replay) = (image(&scene.lane.walls, &scene.writer).await?, image(&second.walls, &again).await?);
        if first == replay { Ok(()) } else { Err(Failure::unequal("the rows the replay holds", &first, &replay)) }
    })
}

/// A body that asks for nothing but the call `call`.
fn body(call: &serde_json::Value) -> Result<Vec<u8>, Failure> {
    let mut parts = serde_json::json!({
        "reason": "tags the lines", "trigger_under": "generic", "transaction_under": "generic", "call": {"kind": call},
    });
    for empty in ["declarations", "kinds_declared", "nodes_begun", "transfers", "starts", "changes", "reads", "joins", "leaves", "keys_begun", "keys_ended", "trigger_facts", "action_facts", "transaction_facts"] {
        let _new = parts.as_object_mut().ok_or_else(|| Failure::missing("object of a body", call))?.insert(String::from(empty), serde_json::json!([]));
    }
    Ok(serde_json::to_vec(&parts)?)
}

#[test]
fn compatible_a_signed_body_gives_its_lists_by_name_and_one_without_them_reads_as_before() -> Result<(), Failure> {
    run(async {
        let scene = Scene::holding().await?;
        let signed = |call: serde_json::Value| -> Result<Unparsed, Failure> {
            let bytes = body(&call)?;
            let action = Primitive::Start.action()?;
            let received = scene.world.received()?.sign(Written::hash_of(&bytes)?, action)?;
            Ok(Unparsed::new(received, bytes))
        };
        let title = |text: &str| serde_json::json!({"arguments": [{"parameter": "title", "value": {"type": "text", "value": text}}], "units": []});
        let tag = serde_json::json!([{"parameter": "tag", "value": {"type": "text", "value": "a tag"}}]);
        let listing = signed(serde_json::json!({"name": "lines", "version": 1_i32, "grant": "start", "arguments": tag.clone(), "units": [], "lists": [{"parameter": "lines", "items": [title("one"), title("two")]}]}))?;
        let done = applied(scene.writer.apply(listing).await, "a body that gives a list")?;
        let made = start_rows(&scene.lane.walls, &scene.writer).await?.iter().filter(|row| row.tx() == done.transaction()).count();
        if made != 2 {
            return Err(Failure::unequal("the units the body's two items started", &2, &made));
        }
        let fixed = serde_json::json!({"name": "one", "version": 1_i32, "grant": "start", "arguments": [{"parameter": "title", "value": {"type": "text", "value": "one"}}], "units": []});
        ok(scene.writer.apply(signed(fixed)?).await, "a body that names no lists, of a kind that takes none")?;
        let none = serde_json::json!({"name": "lines", "version": 1_i32, "grant": "start", "arguments": tag, "units": []});
        denied(scene.writer.apply(signed(none)?).await, &caused(Refusal::ArgumentMissing), "a body that names no lists, of a kind that takes one")
    })
}
