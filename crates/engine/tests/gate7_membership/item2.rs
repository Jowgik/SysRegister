//! Item 2: count rules per state are judged on every join, leave, node state move and member state change (design-gates.md, gate 7,
//! Membership). The kind: an open node holds at most two `a` members and an `a` member is in at most two open nodes; a closed node
//! holds at least one `a` member and at most one `b`; every other count is any. Each refusal is checked by its code beside its good case.

use crate::checks::{Audit, audit, imaged, kept, members_rebuilt, node_rows_equal, one_wins, replays, sizes, together};
use crate::common::{Lane, World, lane, run};
use crate::item1::refused_with;
use crate::fixture::{Attrs, Scene, counts_kind};
use engine::kind_rules::refusal::Rule;
use node::link::Beginning;
use std::time::Instant;
use support::failure::Failure;

async fn scene(lane: &Lane) -> Result<Scene, Failure> {
    let world = World::generic();
    let attrs = Attrs::of(&world);
    Box::pin(Scene::open(lane, world, attrs.clone(), &[counts_kind(&attrs)?], 1)).await
}

/// A node past or under its count of members of a state (the membership kind's own refusal, carried whole).
const BOUND: Rule = Rule::Unit(unit::refusal::Refusal::NodeSizeWrong);
/// A member past or under its count of nodes of a state (the membership kind's own refusal, carried whole).
const DEGREE: Rule = Rule::Unit(unit::refusal::Refusal::MemberDegreeWrong);

/// A node begun in `state` by `first`.
async fn node_of(scene: &Scene, state: &str, first: &engine::command::Starting) -> Result<Beginning, Failure> {
    let (begin, node) = scene.begins(1, state, &[first], None, None)?;
    scene.applies(begin, "a node begins").await?;
    Ok(node)
}


#[test]
fn correct_a_join_past_the_upper_bound_is_refused_beside_the_join_inside_it() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (one, two, three) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "open", &one).await?;
        scene.applies(scene.joins(&two, &node)?, "the second a member joins: inside the upper bound of 2").await?;
        scene.refuses(scene.joins(&three, &node)?, BOUND, "the third a member joins: past the upper bound of 2").await
    })
}

#[test]
fn correct_a_member_in_a_third_open_node_is_refused_beside_the_second() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (shared, first, second, third) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let one = node_of(&scene, "open", &first).await?;
        let two = node_of(&scene, "open", &second).await?;
        let three = node_of(&scene, "open", &third).await?;
        scene.applies(scene.joins(&shared, &one)?, "the member is in a first open node").await?;
        scene.applies(scene.joins(&shared, &two)?, "the member is in a second open node: inside its bound of 2").await?;
        scene.refuses(scene.joins(&shared, &three)?, DEGREE, "the member is in a third open node: past its bound of 2").await
    })
}

#[test]
fn correct_a_leave_under_the_lower_bound_is_refused_beside_the_leave_above_it() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (first, second) = (scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "closed", &first).await?;
        scene.applies(scene.joins(&second, &node)?, "a second a member joins the closed node").await?;
        scene.applies(scene.leaves(&second, &node)?, "one of two a members leaves: a closed node holds at least one").await?;
        scene.refuses(scene.leaves(&first, &node)?, BOUND, "the last a member leaves: under the lower bound of 1").await
    })
}

#[test]
fn correct_a_node_state_move_that_breaks_the_new_state_is_refused_beside_the_move_that_holds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (a, b1, b2) = (scene.started("a", 1).await?, scene.started("b", 1).await?, scene.started("b", 1).await?);
        let with_a = node_of(&scene, "open", &a).await?;
        let only_b = node_of(&scene, "open", &b1).await?;
        scene.applies(scene.moves_node(&with_a, "closed")?, "an open node with an a member closes: it holds at least one").await?;
        scene.refuses(scene.moves_node(&only_b, "closed")?, BOUND, "an open node with no a member closes: under the lower bound of 1").await?;
        scene.applies(scene.joins(&b2, &only_b)?, "a second b member joins the open node").await?;
        scene.refuses(scene.moves_node(&only_b, "closed")?, BOUND, "an open node with two b members closes: past the upper bound of 1 b").await
    })
}

#[test]
fn correct_a_member_state_change_that_breaks_its_node_is_refused_beside_the_one_that_holds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (alone, one, other) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "closed", &alone).await?;
        scene.applies(scene.joins(&one, &node)?, "a second a member joins the closed node").await?;
        scene.applies(scene.moves_member(&one, "b")?, "one of two a members becomes b: the closed node keeps one a").await?;
        scene.refuses(scene.moves_member(&alone, "b")?, BOUND, "the last a member becomes b: the closed node holds no a").await?;
        scene.applies(scene.moves_member(&other, "b")?, "a member of no node becomes b").await
    })
}

#[test]
fn immutable_a_count_rule_never_changes_or_removes_a_row_it_judged() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (first, second, third) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "open", &first).await?;
        let steps = [scene.joins(&second, &node)?, scene.joins(&third, &node)?, scene.leaves(&second, &node)?, scene.joins(&third, &node)?, scene.moves_node(&node, "closed")?];
        let mut before = imaged(&lane, &scene).await?;
        for (place, command) in steps.into_iter().enumerate() {
            let _outcome = scene.apply(command).await?;
            let after = imaged(&lane, &scene).await?;
            kept(&before, &after).map_err(|failure| failure.within(&place))?;
            before = after;
        }
        let rows = members_rebuilt(&lane, &scene).await?;
        let held = rows.get(&node.id()).ok_or_else(|| Failure::missing("membership row of the node", &node.id()))?;
        let own = before.memberships.iter().filter(|row| row.contains(&node.id().to_string())).count();
        // The leave is a row beside the join it ends: begin, join, leave, join.
        if held.0.len() == 2 && own == 4 { Ok(()) } else { Err(Failure::unequal("the members of the node and its membership rows", &(2_i32, 4_i32), &(held.0.len(), own))) }
    })
}

#[test]
fn deterministic_the_judgments_of_a_node_replay_to_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (first, second, third) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "open", &first).await?;
        scene.applies(scene.joins(&second, &node)?, "second joins").await?;
        scene.refuses(scene.joins(&third, &node)?, BOUND, "third refused").await?;
        scene.applies(scene.leaves(&second, &node)?, "second leaves").await?;
        scene.applies(scene.joins(&third, &node)?, "third joins").await?;
        let held = scene.log.lock()?.len();
        replays(&lane, &scene, (held.checked_sub(2).ok_or_else(|| Failure::overflow("the place of the act before the last"))?, held.checked_sub(1).ok_or_else(|| Failure::overflow("the place of the last act"))?)).await
    })
}

#[test]
fn ssot_the_members_and_count_of_a_node_are_what_its_membership_rows_rebuild() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (first, second, third) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "open", &first).await?;
        scene.applies(scene.joins(&second, &node)?, "second joins").await?;
        scene.applies(scene.leaves(&first, &node)?, "first leaves").await?;
        let rebuilt = members_rebuilt(&lane, &scene).await?;
        let (held, count) = rebuilt.get(&node.id()).ok_or_else(|| Failure::missing("membership row of the node", &node.id()))?;
        if held.len() != 1 || !held.contains(&second.unit()) || *count != 1 {
            return Err(Failure::unequal("the members the rows rebuild, and their count", &([second.unit()], 1), &(held, count)));
        }
        scene.applies(scene.joins(&third, &node)?, "the writer's memory agrees with the rows: one member held, a second a fits").await?;
        scene.refuses(scene.joins(&first, &node)?, BOUND, "the writer's memory agrees with the rows: two a members held, a third is past the bound").await
    })
}

#[test]
fn audited_a_join_a_refusal_and_a_leave_name_their_agent_action_reason_and_cause() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (first, second, third) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "open", &first).await?;
        scene.applies(scene.joins(&second, &node)?, "joins").await?;
        scene.refuses(scene.joins(&third, &node)?, BOUND, "refused").await?;
        scene.applies(scene.leaves(&second, &node)?, "leaves").await?;
        let found = audit(&lane, &scene.writer).await?;
        let acts: Vec<&Audit> = found.iter().filter(|each| ["joins a node", "leaves a node"].contains(&each.reason.as_str())).collect();
        let refused: Vec<&&Audit> = acts.iter().filter(|each| each.refusal.is_some()).collect();
        let named = acts.iter().all(|each| each.agent == scene.world.agent && !each.action.is_nil());
        if acts.len() == 3 && refused.len() == 1 && refused.iter().all(|each| each.refusal == Some("JG1216")) && named {
            Ok(())
        } else {
            Err(Failure::unequal("the audit of the acts", "three acts of the agent, one refused JG1216", &acts))
        }
    })
}

#[test]
fn atomic_one_act_that_joins_two_members_past_the_bound_leaves_no_row_of_either() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let (first, second, third) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
        let node = node_of(&scene, "open", &first).await?;
        let before = imaged(&lane, &scene).await?;
        let both = scene.world.command("joins two members", Vec::new())?.joining(&second, &node).joining(&third, &node);
        scene.refuses(both, BOUND, "two joins in one act, the second past the bound").await?;
        let after = imaged(&lane, &scene).await?;
        node_rows_equal(&before, &after)?;
        if after.memberships == before.memberships { Ok(()) } else { Err(Failure::unequal("the membership rows after the refused act", &before.memberships, &after.memberships)) }
    })
}

#[test]
fn isolated_one_walls_counts_are_judged_on_its_own_nodes_only() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let (a1, a2, a3) = (one.started("a", 1).await?, one.started("a", 1).await?, one.started("a", 1).await?);
        let full = node_of(&one, "open", &a1).await?;
        one.applies(one.joins(&a2, &full)?, "the first wall's node holds two").await?;
        let (b1, b2, b3) = (two.started("a", 1).await?, two.started("a", 1).await?, two.started("a", 1).await?);
        let other = node_of(&two, "open", &b1).await?;
        let before = imaged(&lane, &one).await?;
        two.applies(two.joins(&b2, &other)?, "the second wall's node holds two, not three").await?;
        two.refuses(two.joins(&b3, &other)?, BOUND, "the second wall's third is past its own node's bound").await?;
        one.refuses(one.joins(&a3, &full)?, BOUND, "the first wall's third is past its own node's bound").await?;
        let ids = (full.id(), other.id());
        let first_rows = members_rebuilt(&lane, &one).await?;
        let second_rows = members_rebuilt(&lane, &two).await?;
        if first_rows.contains_key(&ids.1) || second_rows.contains_key(&ids.0) {
            return Err(Failure::unequal("whether the first wall's rows hold the second's node, and the second's the first's", &(false, false), &(first_rows.contains_key(&ids.1), second_rows.contains_key(&ids.0))));
        }
        let after = imaged(&lane, &one).await?;
        node_rows_equal(&before, &after).map_err(|failure| failure.within("the first wall's own refusal and the second wall's acts"))
    })
}

#[test]
fn concurrent_two_joins_for_the_last_place_of_a_node_give_one_winner_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        for round in 1..=20_usize {
            let (first, left, right) = (scene.started("a", 1).await?, scene.started("a", 1).await?, scene.started("a", 1).await?);
            let node = node_of(&scene, "open", &first).await?;
            let got = together(&scene.writer, scene.joins(&left, &node)?, scene.joins(&right, &node)?).await?;
            one_wins(&got, "JG1216").map_err(|failure| failure.within(&round))?;
            let rebuilt = members_rebuilt(&lane, &scene).await?;
            let held = rebuilt.get(&node.id()).ok_or_else(|| Failure::missing("membership row of the node", &node.id()).within(&round))?.0.len();
            if held != 2 {
                return Err(Failure::unequal("the members the node holds", &2, &held).within(&round));
            }
        }
        Ok(())
    })
}

#[test]
fn load_a_join_as_the_wall_holds_more_nodes_of_the_kind() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let mut figures = Vec::new();
        let mut made = 0_usize;
        for target in [10_usize, 50, 100, 200] {
            while made < target {
                let member = scene.started("a", 1).await?;
                let _node = node_of(&scene, "open", &member).await?;
                made += 1;
            }
            let (member, joiner) = (scene.started("a", 1).await?, scene.started("a", 1).await?);
            let node = node_of(&scene, "open", &member).await?;
            made += 1;
            let begun = Instant::now();
            scene.applies(scene.joins(&joiner, &node)?, "a join").await?;
            figures.push((made, begun.elapsed().as_millis()));
        }
        let image = imaged(&lane, &scene).await?;
        support::say!("load figures, a join with N nodes of the kind in the wall (nodes, milliseconds): {figures:?}; rows {:?}", sizes(&image));
        Ok(())
    })
}

#[test]
fn connected_a_join_of_a_member_no_act_started_and_a_join_to_no_node_are_refused_and_recorded() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane).await?;
        let first = scene.started("a", 1).await?;
        let node = node_of(&scene, "open", &first).await?;
        let unstarted = scene.member("a", 1)?;
        let before = imaged(&lane, &scene).await?.headers.len();
        refused_with(&scene, scene.joins(&unstarted, &node)?, "JG1024", "a member no act started").await?;
        let other = scene.started("a", 1).await?;
        let (_unused, nowhere) = scene.begins(1, "open", &[&other], None, None)?;
        refused_with(&scene, scene.joins(&other, &nowhere)?, "JG1023", "a node no act began").await?;
        let after = imaged(&lane, &scene).await?.headers.len();
        // Each refusal is a transaction, and the member started between them is one.
        if Some(after) == before.checked_add(3) { Ok(()) } else { Err(Failure::unequal("the headers after two refusals and a start, three more than before", &before.checked_add(3), &Some(after))) }
    })
}

#[test]
fn enforced_the_upper_bound_is_refused_on_the_begin_path_and_not_judged_by_another_wall() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (scene(&lane).await?, scene(&lane).await?);
        let (a, b, c) = (one.started("a", 1).await?, one.started("a", 1).await?, one.started("a", 1).await?);
        let (past, _node) = one.begins(1, "open", &[&a, &b, &c], None, None)?;
        refused_with(&one, past, "JG1216", "a node begun with three a members at once").await?;
        let node = node_of(&one, "open", &a).await?;
        refused_with(&two, two.joins(&b, &node)?, "JG1023", "another wall's act names the node").await?;
        let (inside, _node) = one.begins(1, "open", &[&b, &c], None, None)?;
        one.applies(inside, "a node begun with two a members at once").await
    })
}
