//! Item 5: rules over a node's members are judged on every act that touches the node (design-gates.md, gate 7, Membership;
//! design.md 4.3: "The writer checks every invariant-bearing node that a changed unit meets, whichever level the call entered
//! by"). The kind: the weights of a node's members sum to at most the node's `limit`, and a node holds at least one member.

use crate::checks::{Audit, audit, imaged, kept, node_rows_equal, one_wins, replays, sizes, tables, together};
use crate::common::{Image, Lane, World, lane, refused, run};
use crate::fixture::{Attrs, Scene, rules_kind};
use crate::item1::{code_of, refused_with};
use engine::cause::Cause;
use engine::command::Starting;
use engine::kind_rules::refusal::Rule;
use node::link::Beginning;
use record::fact::Stance;
use std::time::Instant;
use support::failure::Failure;
use unit::records::Sensitivity;

const RULE: Rule = Rule::Unit(unit::refusal::Refusal::Operator(operators::refusal::Refusal::MustBeLessOrEqual));
const RULE_CODE: &str = "JG1303";
/// The reason of the calls of the atomic check, by which the audit finds them.
const REASON: &str = "calls an operation that begins nodes of a limit";

async fn scene(lane: &Lane) -> Result<Scene, Failure> {
    let world = World::generic();
    let attrs = Attrs::of(&world);
    Box::pin(Scene::open(lane, world, attrs.clone(), &[rules_kind(&attrs, Sensitivity::NotSensitive)?], 1)).await
}

/// A node with the limit `limit`, begun by members of the weights `weights`, applied.
async fn node_of(scene: &Scene, limit: i64, weights: &[i64]) -> Result<(Beginning, Vec<Starting>), Failure> {
    let mut held = Vec::new();
    for weight in weights {
        held.push(scene.started("a", *weight).await?);
    }
    let refs: Vec<&Starting> = held.iter().collect();
    let (begin, node) = scene.begins(1, "open", &refs, Some(limit), None)?;
    scene.applies(begin, "a node begins").await?;
    Ok((node, held))
}

#[test]
fn correct_a_join_that_breaks_the_sum_rule_is_refused_beside_the_join_that_holds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 5, &[2, 2]).await?;
        let (light, heavy) = (scene.started("a", 1).await?, scene.started("a", 2).await?);
        scene.applies(scene.joins(&light, &node)?, "a join: the weights sum to 5, the limit").await?;
        scene.refuses(scene.joins(&heavy, &node)?, RULE, "a join: the weights would sum to 7, over the limit").await
    })
}

#[test]
fn correct_a_node_fact_change_and_a_leave_that_break_a_rule_are_refused_beside_those_that_hold() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, held) = node_of(&scene, 5, &[2, 2]).await?;
        let limit = scene.attrs.limit;
        scene.refuses(scene.states(&node, limit, base::fact::FactValue::number(3), Stance::Assert)?, RULE, "the limit lowered under the sum of the weights").await?;
        scene.applies(scene.states(&node, limit, base::fact::FactValue::number(4), Stance::Assert)?, "the limit lowered to the sum").await?;
        let [first, second] = held.as_slice() else { return Err(Failure::unequal("the count of members of the node", &2, &held.len())) };
        scene.applies(scene.leaves(second, &node)?, "one of two members leaves").await?;
        scene.refuses(scene.leaves(first, &node)?, Rule::Unit(unit::refusal::Refusal::Operator(operators::refusal::Refusal::MustBeGreaterOrEqual)), "the last member leaves: a node holds at least one").await
    })
}

#[test]
fn correct_a_node_begun_without_the_fact_a_rule_reads_is_refused_beside_one_with_it() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let first = scene.started("a", 1).await?;
        let (without, _node) = scene.begins(1, "open", &[&first], None, None)?;
        scene.refuses(without, Rule::Unit(unit::refusal::Refusal::Operator(operators::refusal::Refusal::FactMissing)), "a node with no limit: the rule cannot be read").await?;
        let (with, _node) = scene.begins(1, "open", &[&first], Some(3), None)?;
        scene.applies(with, "a node with its limit").await
    })
}

#[test]
fn correct_a_member_fact_change_that_breaks_its_nodes_rule_is_refused_beside_the_one_that_holds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (_node, held) = node_of(&scene, 5, &[2, 2]).await?;
        let [first, _second] = held.as_slice() else { return Err(Failure::unequal("the count of members of the node", &2, &held.len())) };
        scene.applies(scene.weighs(first, 3)?, "a weight raised to the limit: the weights sum to 5").await?;
        scene.refuses(scene.weighs(first, 4)?, RULE, "a weight raised over the limit: the weights would sum to 6").await
    })
}

#[test]
fn immutable_a_rule_judgment_never_changes_or_removes_a_row() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 5, &[2]).await?;
        let (light, heavy) = (scene.started("a", 1).await?, scene.started("a", 4).await?);
        let steps = [scene.joins(&light, &node)?, scene.joins(&heavy, &node)?, scene.leaves(&light, &node)?, scene.states(&node, scene.attrs.limit, base::fact::FactValue::number(9), Stance::Assert)?];
        let mut before = imaged(&lane, &scene).await?;
        for (place, command) in steps.into_iter().enumerate() {
            let _outcome = scene.apply(command).await?;
            let after = imaged(&lane, &scene).await?;
            kept(&before, &after).map_err(|failure| failure.within(&place))?;
            before = after;
        }
        Ok(())
    })
}

#[test]
fn deterministic_the_rule_judgments_replay_to_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 5, &[2]).await?;
        let (light, heavy) = (scene.started("a", 1).await?, scene.started("a", 4).await?);
        scene.applies(scene.joins(&light, &node)?, "light joins").await?;
        scene.refuses(scene.joins(&heavy, &node)?, RULE, "heavy refused").await?;
        scene.applies(scene.states(&node, scene.attrs.limit, base::fact::FactValue::number(9), Stance::Assert)?, "the limit is raised").await?;
        scene.applies(scene.joins(&heavy, &node)?, "heavy joins").await?;
        let held = scene.log.lock()?.len();
        replays(&lane, &scene, (held.checked_sub(2).ok_or_else(|| Failure::overflow("the place of the act before the last"))?, held.checked_sub(1).ok_or_else(|| Failure::overflow("the place of the last act"))?)).await
    })
}

#[test]
fn ssot_the_limit_a_rule_reads_is_the_last_one_the_node_versions_rebuild() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 3, &[2]).await?;
        let heavy = scene.started("a", 4).await?;
        scene.refuses(scene.joins(&heavy, &node)?, RULE, "weights 6 over the limit 3").await?;
        scene.applies(scene.states(&node, scene.attrs.limit, base::fact::FactValue::number(8), Stance::Assert)?, "the limit is raised to 8").await?;
        let facts: Vec<node::FactRow<base::mark::Read>> = crate::common::rows(&lane.walls, &scene.writer, store::node::FactColumn::Table).await?;
        let last = facts.iter().filter(|row| row.node() == node.id() && row.fact().attribute() == scene.attrs.limit).max_by_key(|row| row.version()).ok_or_else(|| Failure::missing("limit fact of the node", &node.id()))?;
        if last.fact().value() != &base::fact::FactValue::number(8) {
            return Err(Failure::unequal("the last limit the versions rebuild", &base::fact::FactValue::number(8), last.fact().value()));
        }
        scene.applies(scene.joins(&heavy, &node)?, "the writer reads the limit the rows rebuild: 6 is within 8").await
    })
}

#[test]
fn connected_a_join_of_a_member_no_act_started_and_a_fact_of_a_node_no_act_began_are_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 5, &[2]).await?;
        let unstarted = scene.member("a", 1)?;
        refused_with(&scene, scene.joins(&unstarted, &node)?, "JG1024", "a member no act started").await?;
        let other = scene.started("a", 1).await?;
        let (_unused, nowhere) = scene.begins(1, "open", &[&other], Some(3), None)?;
        refused_with(&scene, scene.states(&nowhere, scene.attrs.limit, base::fact::FactValue::number(4), Stance::Assert)?, "JG1023", "a node no act began").await
    })
}

#[test]
fn enforced_a_rule_is_refused_on_every_path_and_not_judged_by_another_walls_node() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let heavy = one.started("a", 9).await?;
        let (by_begin, _node) = one.begins(1, "open", &[&heavy], Some(5), None)?;
        refused_with(&one, by_begin, RULE_CODE, "by a node begun over its limit").await?;
        let (node, _held) = node_of(&one, 5, &[2]).await?;
        refused_with(&one, one.joins(&heavy, &node)?, RULE_CODE, "by a join").await?;
        refused_with(&one, one.states(&node, one.attrs.limit, base::fact::FactValue::number(1), Stance::Assert)?, RULE_CODE, "by a node fact").await?;
        refused_with(&two, two.joins(&heavy, &node)?, "JG1023", "another wall's act names the node and the member").await
    })
}

/// The rows `after` holds that `before` does not, by table, each table that gained a row.
fn added<'a>(before: &Image, after: &'a Image) -> Vec<(&'static str, Vec<&'a String>)> {
    tables(after)
        .into_iter()
        .zip(tables(before))
        .map(|((name, later), (_same, earlier))| (name, later.iter().filter(|row| !earlier.contains(*row)).collect::<Vec<_>>()))
        .filter(|(_name, rows)| !rows.is_empty())
        .collect()
}

#[test]
fn atomic_an_act_with_a_good_node_fact_and_a_join_that_breaks_the_rule_writes_neither() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (scene, stranger) = (scene(&lane).await?, scene(&lane).await?);
        // A node the wall already holds, of limit 5 with a member of weight 2: its rows are read before and after the refused act.
        let (_held_node, _held) = node_of(&scene, 5, &[2]).await?;
        // A call carries no change beside it (OperationNotOne, design.md 4.2), so the good part and the breaking part are one operation's
        // own expansion (4.1). A Join step begins a node stating the node's facts, so `place` has two steps, each beginning a node of
        // the limit the call gives: the first holds the member `first` (the good part), the second the member `second`. `begin` is the
        // first step alone, the good part as its own act.
        let parameters = [
            ("limit", unit::operations::ParameterType::Fact(base::fact::FactType::Number)),
            ("opened", unit::operations::ParameterType::Fact(base::fact::FactType::Text)),
            ("first", unit::operations::ParameterType::Unit(String::from(crate::fixture::MEMBER))),
            ("second", unit::operations::ParameterType::Unit(String::from(crate::fixture::MEMBER))),
        ];
        let first = || unit::operations::Bound::join(crate::fixture::GROUP, "first", &[], &[(scene.attrs.state, "opened"), (scene.attrs.limit, "limit")]);
        let second = || unit::operations::Bound::join(crate::fixture::GROUP, "second", &[], &[(scene.attrs.state, "opened"), (scene.attrs.limit, "limit")]);
        let place = unit::operations::Operation::declared(&parameters, action::operation::Operation::Join, vec![first()?, second()?], &[])?;
        let begin = unit::operations::Operation::declared(&[parameters[0].clone(), parameters[1].clone(), parameters[2].clone()], action::operation::Operation::Join, vec![first()?], &[])?;
        let (shelf, placing) = unit::shelf::Shelf::<unit::operations::Operation>::of(scene.project).declared("place", place)?;
        let (_shelf, beginning) = shelf.declared("begin", begin)?;
        for version in [&placing, &beginning] {
            scene.declare(version).await?;
            scene.applies(scene.carries(&scene.moved(version)?)?, "the wall moves to the operation").await?;
        }
        let call = |name: &str, members: &[&Starting]| -> Result<engine::command::Command, Failure> {
            let handed: Vec<(&str, base::id::Uuid)> = ["first", "second"].into_iter().zip(members).map(|(parameter, member)| (parameter, member.unit())).collect();
            Ok(scene
                .world
                .command(REASON, Vec::new())?
                .calling_handing(name, 1, action::operation::Operation::Join, &[("limit", base::fact::FactValue::number(6)), ("opened", base::fact::FactValue::text("open")?)], &handed)?)
        };
        let (light, other, heavy) = (scene.started("a", 1).await?, scene.started("a", 2).await?, scene.started("a", 9).await?);
        let (before, stranger_before) = (imaged(&lane, &scene).await?, imaged(&lane, &stranger).await?);
        // Correct and enforced: one call, a node of limit 6 holding weight 1 and a node of limit 6 holding weight 9, refused by the
        // node's rule with its exact code.
        let got = scene.apply(call("place", &[&light, &heavy])?).await;
        let code = code_of(&got);
        let refusal = refused(got, &Cause::Kind(RULE), "one call: a node of limit 6 holding weight 1, and a node of limit 6 holding weight 9")?;
        if code != RULE_CODE || Cause::Kind(RULE).code() != RULE_CODE {
            return Err(Failure::unequal("the code the refusal names and the code of the rule", &(RULE_CODE, RULE_CODE), &(code, Cause::Kind(RULE).code())));
        }
        // Atomic: read back from the store, the refused act wrote its own record and nothing else: one header and one trigger, and its
        // own act node (one node row under the kind "act", its one version and its current row, both of the refused transaction).
        // No node of a kind, no node fact or membership, no unit, version, fact, holding or path: no row of either part.
        let after = imaged(&lane, &scene).await?;
        kept(&before, &after)?;
        node_rows_equal(&before, &after)?;
        let written = added(&before, &after);
        let tx = refusal.transaction().to_string();
        let record_only = written.len() == 5
            && written.iter().all(|(name, rows)| {
                rows.len() == 1
                    && rows.iter().all(|row| match *name {
                        "headers" | "triggers" | "node_versions" | "node_current" => row.contains(&tx),
                        "nodes" => row.contains("name: \"act\""),
                        _other => false,
                    })
            });
        if !record_only {
            return Err(Failure::unequal("the rows the refused act wrote, by table", "its own header, trigger and act node, with the node's version and current row", &written));
        }
        // Isolated: the act on this wall wrote no row of another wall.
        let stranger_after = imaged(&lane, &stranger).await?;
        if stranger_after != stranger_before {
            return Err(Failure::unequal("the rows of another wall after the refused act", &stranger_before, &stranger_after));
        }
        // The good part alone applies with the member the refused act held, and writes into each table the check above read: the
        // tables the refused act left unchanged are the ones the good part writes.
        let mid = imaged(&lane, &scene).await?;
        scene.applies(call("begin", &[&light])?, "the good step alone: a node of limit 6 holding weight 1, the member the refused act held").await?;
        let good = imaged(&lane, &scene).await?;
        let wrote: Vec<&str> = added(&mid, &good).into_iter().map(|(name, _rows)| name).collect();
        for table in ["nodes", "node_versions", "node_facts", "node_current", "memberships"] {
            if !wrote.contains(&table) {
                return Err(Failure::missing("table the good part alone writes a row of", &wrote).within(table));
            }
        }
        scene.applies(call("place", &[&other, &scene.started("a", 3).await?])?, "both steps with members that hold: the same call applies").await?;
        // Audited: the refused call is recorded with its rule's code, the caller's agent, an action and its reason; the two calls after it
        // are recorded applied.
        let calls: Vec<Audit> = audit(&lane, &scene.writer).await?.into_iter().filter(|each| each.reason == REASON).collect();
        let named = calls.iter().all(|each| each.agent == scene.world.agent && !each.action.is_nil());
        let outcomes: Vec<Option<&str>> = calls.iter().map(|each| each.refusal).collect();
        if !named || outcomes != [Some(RULE_CODE), None, None] {
            return Err(Failure::unequal("the audit of the calls: the refusals, in order, each act of the agent", &[Some(RULE_CODE), None, None], &calls));
        }
        // Deterministic: the wall's acts replay on a second database to the same outcomes and rows; the control swaps the last call with
        // the start of its member, and the call then names a member no act started.
        let held = scene.log.lock()?.len();
        replays(&lane, &scene, (held.checked_sub(2).ok_or_else(|| Failure::overflow("the place of the act before the last"))?, held.checked_sub(1).ok_or_else(|| Failure::overflow("the place of the last act"))?)).await
    })
}

#[test]
fn isolated_a_rule_sums_the_members_of_its_own_node_only() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let (first, _held) = node_of(&one, 5, &[4]).await?;
        let before = imaged(&lane, &one).await?;
        let (_second, _others) = node_of(&two, 5, &[4]).await?;
        let after = imaged(&lane, &one).await?;
        kept(&before, &after)?;
        if before != after {
            return Err(Failure::unequal("this wall's rows after the other wall's acts", &before, &after));
        }
        let light = one.started("a", 1).await?;
        one.applies(one.joins(&light, &first)?, "the first wall's node: 4 and 1 sum to 5, the other wall's weights are not summed in").await
    })
}

#[test]
fn concurrent_two_joins_that_together_break_the_sum_give_one_winner_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        for round in 1..=20_usize {
            let (node, _held) = node_of(&scene, 5, &[2, 1]).await?;
            let (left, right) = (scene.started("a", 2).await?, scene.started("a", 2).await?);
            let got = together(&scene.writer, scene.joins(&left, &node)?, scene.joins(&right, &node)?).await?;
            one_wins(&got, RULE_CODE).map_err(|failure| failure.within(&round))?;
        }
        Ok(())
    })
}

#[test]
fn audited_a_refused_rule_names_its_agent_reason_and_cause() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 5, &[4]).await?;
        let heavy = scene.started("a", 4).await?;
        scene.refuses(scene.joins(&heavy, &node)?, RULE, "refused").await?;
        let found = audit(&lane, &scene.writer).await?;
        let joins: Vec<&Audit> = found.iter().filter(|each| each.reason == "joins a node").collect();
        let named = joins.iter().all(|each| each.agent == scene.world.agent && !each.action.is_nil());
        if joins.len() == 1 && joins.iter().all(|each| each.refusal == Some(RULE_CODE)) && named { Ok(()) } else { Err(Failure::unequal("the audit of the joins", "one act of the agent, refused JG1303", &joins)) }
    })
}

#[test]
fn private_a_sensitive_fact_a_node_rule_reads_is_not_stored_as_plaintext() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let world = World::generic();
        let attrs = Attrs::of(&world);
        let scene = Box::pin(Scene::open(&lane, world, attrs.clone(), &[rules_kind(&attrs, Sensitivity::Sensitive)?], 1)).await?;
        let (node, _held) = node_of(&scene, 4242, &[2]).await?;
        let image = imaged(&lane, &scene).await?;
        let wanted = base::fact::FactValue::number(4242).encode();
        let plain = wanted.iter().map(u8::to_string).collect::<Vec<_>>().join(", ");
        let stored = image.node_facts.iter().any(|row| row.contains(&node.id().to_string()) && row.contains(&plain));
        if stored { Err(Failure::standing("sensitive limits a rule reads, stored as plaintext bytes in node_facts", &[4242_i32])) } else { Ok(()) }
    })
}

#[test]
fn load_a_join_as_the_node_holds_more_members() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (node, _held) = node_of(&scene, 1_000_000, &[1]).await?;
        let mut figures = Vec::new();
        let mut members = 1_usize;
        for target in [10_usize, 50, 100, 190] {
            while members < target {
                let member = scene.started("a", 1).await?;
                scene.applies(scene.joins(&member, &node)?, "a join").await?;
                members += 1;
            }
            let member = scene.started("a", 1).await?;
            let begun = Instant::now();
            scene.applies(scene.joins(&member, &node)?, "a join").await?;
            members += 1;
            figures.push((members, begun.elapsed().as_millis()));
        }
        let image = imaged(&lane, &scene).await?;
        support::say!("load figures, a join under the two rules with N members in the node (members, milliseconds): {figures:?}; rows {:?}", sizes(&image));
        Ok(())
    })
}
