//! Item 4: a pair of states whose two sides can never both be met is refused at declaration, JG1214 (design-gates.md, gate 7,
//! Membership; founder-rulings.md#atoms-and-units, 2026-11-18: "ok. agreed. refuse": only a pair where one side requires at least 1
//! and the other allows at most 0). A body reaches the engine as data in the act that declares a version, so the checks send a
//! body made by hand, as an outside caller could, beside the bodies the typed maker refuses itself.

use crate::checks::{Audit, audit, carried, imaged, kept, one_wins, replays};
use crate::common::{Lane, World, lane, run};
use crate::fixture::{Attrs, GROUP, Scene, counts_kind, open_kind};
use crate::item1::refused_with;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::ActFact;
use engine::kind_rules::carried::Act;
use engine::kind_rules::refusal::Rule;
use std::time::Instant;
use support::failure::Failure;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::Shelf;
use engine::kind_rules::kinds::HeldKind;

/// A kind of one node state and one member state with the rule given: node side, member side.
fn stating(per_node: Count, per_member: Count) -> Result<Stating, Refusal> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a"], Direction::Flat)?.rule("open", "a", per_node, per_member)
}

/// The body of the valid kind that holds `between(0, 9)` on its member side, written as bytes, then its member side turned to at
/// most 0: the body a caller who writes the bytes by hand sends.
fn contradicting_body() -> Result<Vec<u8>, Failure> {
    let valid = stating(Count::at_least(1), Count::between(0, 9)?).and_then(Stating::declared)?;
    let (_shelf, version) = Shelf::<Membership>::of(Uuid::nil()).declared(GROUP, valid)?;
    let body = version.encoded();
    // An upper bound is written as its case number (Top::AtMost, 2, eight bytes) and then its count, eight bytes.
    let (nine, zero) = ([&2_i64.to_be_bytes()[..], &9_usize.to_be_bytes()].concat(), [&2_i64.to_be_bytes()[..], &0_usize.to_be_bytes()].concat());
    let at: Vec<usize> = body.windows(nine.len()).enumerate().filter(|(_at, run)| *run == nine.as_slice()).map(|(at, _run)| at).collect();
    let [only] = at.as_slice() else {
        return Err(Failure::unequal("the count of places the member side's upper bound is written at in the body", &1, &at));
    };
    let (before, after) = (body.get(..*only), only.checked_add(nine.len()).and_then(|end| body.get(end..)));
    match (before, after) {
        (Some(before), Some(after)) => Ok([before, zero.as_slice(), after].concat()),
        (None, _) | (_, None) => Err(Failure::missing("upper bound at the place, inside the body,", only)),
    }
}

/// The six facts that state a version of the kind named `GROUP` whose body is `body`, as the project declares it or as a wall moves to it,
/// stated by hand as an outside caller states them: the body is data, so no `Carried` is made from it and the writer is the one to refuse it.
fn carrying(body: &[u8], version: i64, moved: bool, project: Uuid) -> Result<Vec<ActFact>, Failure> {
    use base::fact::FactValue;
    let [act, project_attribute, name, version_attribute, class, text] = support::project::carried_attributes()?;
    Ok(vec![
        ActFact::new(act, FactValue::number(if moved { Act::Moved } else { Act::Declared }.number())),
        ActFact::new(project_attribute, FactValue::text(project.to_string())?),
        ActFact::new(name, FactValue::text(GROUP)?),
        ActFact::new(version_attribute, FactValue::number(version)),
        ActFact::new(class, FactValue::number(2)),
        ActFact::new(text, FactValue::bytes(body)?),
    ])
}

async fn scene(lane: &Lane) -> Result<Scene, Failure> {
    let world = World::generic();
    let attrs = Attrs::of(&world);
    Box::pin(Scene::open(lane, world, attrs.clone(), &[counts_kind(&attrs)?], 1)).await
}

#[test]
fn correct_a_kind_whose_node_side_needs_one_and_whose_member_side_allows_none_is_refused_jg1214_beside_the_kinds_that_are_not() -> Result<(), Failure> {
    let refused = |per_node: Count, per_member: Count| stating(per_node, per_member).and_then(Stating::declared).map(|_kind| ());
    let both = (
        refused(Count::at_least(1), Count::at_most(0)),
        refused(Count::between(2, 4)?, Count::at_most(0)),
        refused(Count::at_most(0), Count::at_least(1)),
        refused(Count::at_most(0), Count::between(3, 3)?),
    );
    let accepted = (
        refused(Count::at_least(1), Count::any()),
        refused(Count::at_least(2), Count::at_most(1)),
        refused(Count::any(), Count::at_most(0)),
        refused(Count::at_most(0), Count::any()),
        refused(Count::at_least(1), Count::at_least(1)),
    );
    let right = Err(Refusal::DesignInconsistent);
    if both == (right.clone(), right.clone(), right.clone(), right.clone()) && accepted == (Ok(()), Ok(()), Ok(()), Ok(()), Ok(())) {
        Ok(())
    } else {
        Err(Failure::unrefused(&Refusal::DesignInconsistent, &(both, accepted)).within("the four contradicting pairs are each refused, and the five others declared"))
    }
}

#[test]
fn correct_a_body_that_declares_such_a_pair_is_refused_jg1214_by_the_project_and_by_the_wall() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let body = contradicting_body()?;
        let decoded = unit::shelf::Stored::of(2, GROUP, 2, &body).map(|_kind| ());
        if decoded != Err(Refusal::DesignInconsistent) {
            // The stored kind's decode went through another door than the one that judges the pair.
            return Err(Failure::unrefused(&Refusal::DesignInconsistent, &decoded).within("the decode of a stored kind with a contradicting pair"));
        }
        let by_project = scene.project_writer.apply(scene.project_carries_facts(carrying(&body, 2, false, scene.project)?)?).await;
        let (want, got) = (Cause::Kind(Rule::Unit(Refusal::DesignInconsistent)), crate::item1::code_of(&by_project));
        if got != want.code() {
            return Err(Failure::unrefused(&want, &by_project).within("the project's declaring act"));
        }
        let by_wall = scene.apply(scene.carries_facts(carrying(&body, 2, true, scene.project)?)?).await;
        let got = crate::item1::code_of(&by_wall);
        if got == want.code() { Ok(()) } else { Err(Failure::unrefused(&want, &by_wall).within("the wall's move")) }
    })
}

#[test]
fn immutable_a_refused_declaration_adds_no_kind_row_and_an_accepted_one_leaves_the_version_before_it() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let before = carried(&lane, &scene.writer).await?;
        let image = imaged(&lane, &scene).await?;
        let refused = scene.apply(scene.carries_facts(carrying(&contradicting_body()?, 2, true, scene.project)?)?).await;
        if crate::item1::code_of(&refused) == "applied" || matches!(refused, Ok(engine::outcome::Outcome::Applied(_))) {
            return Err(Failure::unrefused(&Refusal::DesignInconsistent, &refused).within("the contradicting kind"));
        }
        let held = carried(&lane, &scene.writer).await?;
        if held != before {
            return Err(Failure::unequal("the kind versions the wall's acts carry after a refused declaration", &before, &held));
        }
        let next = counts_kind(&scene.attrs)?;
        let (_shelf, second) = Shelf::<Membership>::of(scene.project).declared(GROUP, next.clone()).and_then(|(shelf, _first)| shelf.declared(GROUP, next))?;
        scene.declare(&second).await?;
        scene.applies(scene.carries(&scene.moved(&second)?)?, "a valid version 2 is moved to").await?;
        let after = carried(&lane, &scene.writer).await?;
        let imaged_after = imaged(&lane, &scene).await?;
        kept(&image, &imaged_after)?;
        if after.len() == before.len().checked_add(1).ok_or_else(|| Failure::overflow("the count of kind versions"))? && before.iter().all(|row| after.contains(row)) { Ok(()) } else { Err(Failure::unequal("the kind versions the wall's acts carry, each one before kept and one more", &before, &after)) }
    })
}

#[test]
fn deterministic_a_wall_that_moved_and_refused_a_kind_replays_to_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let next = counts_kind(&scene.attrs)?;
        let (_shelf, second) = Shelf::<Membership>::of(scene.project).declared(GROUP, next.clone()).and_then(|(shelf, _first)| shelf.declared(GROUP, next))?;
        scene.declare(&second).await?;
        scene.refuses(scene.carries_facts(carrying(&contradicting_body()?, 2, true, scene.project)?)?, Rule::Unit(Refusal::DesignInconsistent), "the contradicting kind").await?;
        scene.applies(scene.carries(&scene.moved(&second)?)?, "the valid version 2").await?;
        let held = scene.log.lock()?.len();
        replays(&lane, &scene, (held.checked_sub(2).ok_or_else(|| Failure::overflow("the place of the act before the last"))?, held.checked_sub(1).ok_or_else(|| Failure::overflow("the place of the last act"))?)).await
    })
}

#[test]
fn ssot_the_kind_in_force_is_what_the_wall_declaration_rows_rebuild() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let rows = carried(&lane, &scene.writer).await?;
        let mut kinds = Vec::new();
        for each in &rows {
            let row = each.row(scene.writer.wall(), base::id::issue());
            if row.name() == GROUP {
                kinds.push(crate::fixture::stored_membership(row.held().class().number(), row.name(), row.version(), &row.held().encoded())?);
            }
        }
        let [held] = kinds.as_slice() else { return Err(Failure::unequal("the count of versions of the node kind in the wall's acts", &1, &kinds)) };
        let want = counts_kind(&scene.attrs)?;
        let same = held.body().rule("open", "a") == want.rule("open", "a") && held.body().rule("closed", "a") == want.rule("closed", "a") && held.body().node_states() == want.node_states();
        if same && held.version() == 1 { Ok(()) } else { Err(Failure::unequal("the kind the rows rebuild, the one declared, at version 1", &(want, 1_i32), held)) }
    })
}

#[test]
fn connected_a_refused_declaration_is_a_recorded_transaction_and_a_node_of_a_kind_not_held_is_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let before = imaged(&lane, &scene).await?.headers.len();
        let _refused = scene.apply(scene.carries_facts(carrying(&contradicting_body()?, 2, true, scene.project)?)?).await;
        let after = imaged(&lane, &scene).await?.headers.len();
        let want = before.checked_add(1).ok_or_else(|| Failure::overflow("the count of headers"))?;
        if after != want {
            return Err(Failure::unequal("the headers after a refused declaration, which is one transaction", &want, &after));
        }
        let first = scene.started("a", 1).await?;
        let (begin, _node) = scene.begins(9, "open", &[&first], None, None)?;
        scene.refuses(begin, Rule::UnitOfNoKindInForce, "a node begun under a version the wall does not hold").await
    })
}

#[test]
fn enforced_a_declaration_with_a_missing_rule_or_a_contradicting_pair_never_becomes_the_kind_in_force() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let missing = Membership::stating(Uuid::nil(), Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "closed"], &["a"], Direction::Flat)
            .and_then(|stating| stating.rule("open", "a", Count::any(), Count::any()))
            .and_then(Stating::declared)
            .map(|_kind| ());
        if missing != Err(Refusal::RuleMissing) {
            return Err(Failure::unrefused(&Refusal::RuleMissing, &missing).within("a pair of states with no rule"));
        }
        let body = contradicting_body()?;
        for (moved, who) in [(false, "the project"), (true, "the wall")] {
            let got = if moved { scene.apply(scene.carries_facts(carrying(&body, 2, true, scene.project)?)?).await } else { scene.project_writer.apply(scene.project_carries_facts(carrying(&body, 2, false, scene.project)?)?).await };
            if matches!(got, Ok(engine::outcome::Outcome::Applied(_))) {
                return Err(Failure::unrefused(&Refusal::DesignInconsistent, &got).within("a body whose pair can never be met").within(who));
            }
        }
        let first = scene.started("a", 1).await?;
        let (begin, _node) = scene.begins(1, "open", &[&first], None, None)?;
        scene.applies(begin, "the wall still holds version 1: a node begins under it").await
    })
}

#[test]
fn atomic_a_move_refused_for_its_pair_changes_no_row_of_the_wall() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let first = scene.started("a", 1).await?;
        let (begin, node) = scene.begins(1, "open", &[&first], None, None)?;
        scene.applies(begin, "a node").await?;
        let before = imaged(&lane, &scene).await?;
        let rows_before = carried(&lane, &scene.writer).await?;
        let _refused = scene.apply(scene.carries_facts(carrying(&contradicting_body()?, 2, true, scene.project)?)?).await;
        let after = imaged(&lane, &scene).await?;
        crate::checks::node_rows_equal(&before, &after)?;
        let rows_after = carried(&lane, &scene.writer).await?;
        if rows_after != rows_before {
            return Err(Failure::unequal("the wall's carried versions after a refused move", &rows_before, &rows_after));
        }
        scene.applies(scene.moves_node(&node, "closed")?, "the node is judged by the version in force still").await
    })
}

#[test]
fn isolated_a_wall_that_refuses_a_kind_leaves_another_wall_on_its_version() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let before = carried(&lane, &two.writer).await?;
        let _refused = one.apply(one.carries_facts(carrying(&contradicting_body()?, 2, true, one.project)?)?).await;
        let after = carried(&lane, &two.writer).await?;
        if after != before {
            return Err(Failure::unequal("another wall's carried versions after a refused move", &before, &after));
        }
        let first = two.started("a", 1).await?;
        let (begin, _node) = two.begins(1, "open", &[&first], None, None)?;
        two.applies(begin, "the other wall still begins a node under its version").await
    })
}

#[test]
fn concurrent_two_declarations_of_the_same_next_version_give_one_winner_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let body = open_kind(&scene.attrs, false, false)?;
        let mut shelf = Shelf::<Membership>::of(scene.project);
        let mut versions = Vec::new();
        for _each in 0_i32..21_i32 {
            let (next, version) = shelf.declared(GROUP, body.clone())?;
            shelf = next;
            versions.push(version);
        }
        // Version 1 of the group kind is the one Scene::open declared in the project; the rounds race on versions 2 to 21.
        let (_one, rest) = versions.split_first().ok_or_else(|| Failure::missing("first version", &versions))?;
        let [_held] = scene.versions.as_slice() else { return Err(Failure::unequal("the count of versions of the node kind the scene declared", &1, &scene.versions)) };
        for (round, version) in rest.iter().enumerate() {
            let (one, two) = (scene.project_carries(&scene.declared(version)?)?, scene.project_carries(&scene.declared(version)?)?);
            let got = crate::checks::together(&scene.project_writer, one, two).await?;
            one_wins(&got, "JG1254").map_err(|failure| failure.within(&round))?;
        }
        Ok(())
    })
}

#[test]
fn audited_a_refused_declaration_names_its_agent_reason_and_cause() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let _refused = scene.apply(scene.carries_facts(carrying(&contradicting_body()?, 2, true, scene.project)?)?).await;
        let found = audit(&lane, &scene.writer).await?;
        let acts: Vec<&Audit> = found.iter().filter(|each| each.reason == "carries a kind version").collect();
        let named = acts.iter().all(|each| each.agent == scene.world.agent && !each.action.is_nil());
        let refused = acts.iter().filter(|each| each.refusal.is_some()).count();
        if refused == 1 && named { Ok(()) } else { Err(Failure::unequal("the audit of the declarations", "every act of the agent, one refused", &acts)) }
    })
}

#[test]
fn load_a_kind_of_many_states_is_declared_and_read_back_as_the_states_grow() -> Result<(), Failure> {
    let mut figures = Vec::new();
    for size in [5_usize, 10, 20, 40] {
        let names: Vec<String> = (0..size).map(|each| format!("s{each}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let begun = Instant::now();
        let mut stating = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &refs, &refs, Direction::Flat)?;
        for node in &refs {
            for member in &refs {
                stating = stating.rule(node, member, Count::at_least(1), Count::any())?;
            }
        }
        let kind = stating.declared()?;
        let (_shelf, version) = Shelf::<Membership>::of(Uuid::nil()).declared(GROUP, kind)?;
        let read = crate::fixture::stored_membership(2, GROUP, 1, &version.encoded())?;
        figures.push((size.checked_mul(size).ok_or_else(|| Failure::overflow("the count of state pairs"))?, begun.elapsed().as_micros(), read.version()));
    }
    support::say!("load figures, a kind of N state pairs declared, encoded and read back (pairs, microseconds, version): {figures:?}");
    Ok(())
}

/// Connected, beside the committed check of the same name: a node begun under a version of the kind that no declaration made is
/// refused by its code (JG1253, the code item 1 reads for the same case), and the wall's node under version 1 begins.
#[test]
fn connected_a_node_begun_under_a_version_no_declaration_made_is_refused_jg1253() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let first = scene.started("a", 1).await?;
        let (past, _node) = scene.begins(9, "open", &[&first], None, None)?;
        refused_with(&scene, past, "JG1253", "a node begun under version 9, which no declaration made").await?;
        let (held, _node) = scene.begins(1, "open", &[&first], None, None)?;
        scene.applies(held, "a node begun under version 1").await
    })
}
