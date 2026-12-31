//! Item 3: pair uniqueness and no duplicate sets are off until declared, and enforced once declared (design-gates.md, gate 7,
//! Membership; founder-rulings.md#atoms-and-units, 2026-11-18: "no. we do have an option to declare all. but we must enforce what
//! developer declares"). The project declares four versions of one node kind: 1 declares neither rule, 2 pair uniqueness, 3 no
//! duplicate sets, 4 both. A wall takes the version a check names.

use crate::checks::{Audit, audit, carried, imaged, kept, node_rows_equal, one_wins, replays, sizes, together};
use crate::common::{Lane, World, lane, run};
use crate::fixture::{Attrs, Scene, open_kind};
use crate::item1::refused_with;
use engine::command::Starting;
use engine::kind_rules::refusal::Rule;
use node::link::Beginning;
use std::time::Instant;
use support::failure::Failure;
use unit::membership::{Duplicates, Membership, Pairs};
use engine::kind_rules::kinds::HeldKind;

const REPEATED: &str = "JG1233";

fn four(attrs: &Attrs) -> Result<[Membership; 4], Failure> {
    Ok([open_kind(attrs, false, false)?, open_kind(attrs, true, false)?, open_kind(attrs, false, true)?, open_kind(attrs, true, true)?])
}

/// A wall on version `moved` of the four.
async fn scene(lane: &Lane, moved: usize) -> Result<Scene, Failure> {
    let world = World::generic();
    let attrs = Attrs::of(&world);
    Box::pin(Scene::open(lane, world, attrs.clone(), &four(&attrs)?, moved)).await
}

/// `members` started in `a`.
async fn members<const N: usize>(scene: &Scene) -> Result<[Starting; N], Failure> {
    let mut made = Vec::new();
    for _each in 0..N {
        made.push(scene.started("a", 1).await?);
    }
    made.try_into().map_err(|wrong: Vec<Starting>| Failure::unequal("the count of members started", &N, &wrong.len()))
}

/// A node begun by `held`, applied.
async fn begun(scene: &Scene, held: &[&Starting]) -> Result<Beginning, Failure> {
    let (begin, node) = scene.begins(1, "open", held, None, None)?;
    scene.applies(begin, "a node begins").await?;
    Ok(node)
}

const PAIR_REPEATED: Rule = Rule::Unit(unit::refusal::Refusal::PairRepeated);

const SET_REPEATED: Rule = Rule::Unit(unit::refusal::Refusal::NodeDuplicated);

#[test]
fn correct_a_pair_in_two_nodes_is_judged_only_once_the_kind_declares_pair_uniqueness() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let off = scene(&lane, 1).await?;
        let [x, y] = members::<2>(&off).await?;
        let _first = begun(&off, &[&x, &y]).await?;
        let _again = begun(&off, &[&x, &y]).await?;
        let on = scene(&lane, 2).await?;
        let [x, y, z] = members::<3>(&on).await?;
        let _first = begun(&on, &[&x, &y]).await?;
        let _share_one = begun(&on, &[&x, &z]).await?;
        let (begin, _node) = on.begins(1, "open", &[&x, &y], None, None)?;
        on.refuses(begin, PAIR_REPEATED, "the pair x, y in a second node, begun").await
    })
}

#[test]
fn correct_a_join_that_repeats_a_pair_is_refused_beside_the_join_that_does_not() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 2).await?;
        let [x, y, z, w] = members::<4>(&scene).await?;
        let _held = begun(&scene, &[&x, &y]).await?;
        let other = begun(&scene, &[&x, &z]).await?;
        scene.applies(scene.joins(&w, &other)?, "a join of a member that makes no pair repeat").await?;
        scene.refuses(scene.joins(&y, &other)?, PAIR_REPEATED, "the join that makes x, y a pair of a second node").await
    })
}

#[test]
fn correct_a_set_held_by_two_nodes_is_judged_only_once_the_kind_declares_no_duplicates() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let off = scene(&lane, 1).await?;
        let [x, y] = members::<2>(&off).await?;
        let _first = begun(&off, &[&x, &y]).await?;
        let _same = begun(&off, &[&x, &y]).await?;
        let on = scene(&lane, 3).await?;
        let [x, y, z] = members::<3>(&on).await?;
        let _first = begun(&on, &[&x, &y]).await?;
        let bigger = begun(&on, &[&x, &y, &z]).await?;
        let (begin, _node) = on.begins(1, "open", &[&x, &y], None, None)?;
        on.refuses(begin, SET_REPEATED, "the set x, y in a second node, begun").await?;
        on.refuses(on.leaves(&z, &bigger)?, SET_REPEATED, "a leave that makes a node hold the set another node holds").await
    })
}

#[test]
fn correct_the_two_rules_are_declared_apart_a_set_of_one_repeats_under_pairs_and_a_pair_repeats_under_sets() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let pairs = scene(&lane, 2).await?;
        let [x] = members::<1>(&pairs).await?;
        let _one = begun(&pairs, &[&x]).await?;
        let _two = begun(&pairs, &[&x]).await?;
        let sets = scene(&lane, 3).await?;
        let [x, y, z, w] = members::<4>(&sets).await?;
        let _first = begun(&sets, &[&x, &y, &z]).await?;
        let _second = begun(&sets, &[&x, &y, &w]).await?;
        let (begin, _node) = sets.begins(1, "open", &[&w], None, None)?;
        sets.applies(begin, "a first singleton set").await?;
        let (second, _node) = sets.begins(1, "open", &[&w], None, None)?;
        sets.refuses(second, SET_REPEATED, "the same singleton set twice, under no duplicates").await
    })
}

#[test]
fn correct_a_move_to_a_version_with_pair_uniqueness_is_refused_while_a_pair_repeats() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 1).await?;
        let [x, y] = members::<2>(&scene).await?;
        let _first = begun(&scene, &[&x, &y]).await?;
        let _again = begun(&scene, &[&x, &y]).await?;
        scene.refuses(scene.moving(2)?, Rule::MoveBreaksUnit, "a wall that holds x, y in two nodes moves to the version that declares pair uniqueness").await
    })
}

#[test]
fn immutable_a_refused_pair_changes_no_row_and_no_node_row_is_removed() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 4).await?;
        let [x, y, z] = members::<3>(&scene).await?;
        let first = begun(&scene, &[&x, &y]).await?;
        let steps = [scene.begins(1, "open", &[&x, &y], None, None)?.0, scene.begins(1, "open", &[&x, &z], None, None)?.0, scene.joins(&z, &first)?, scene.leaves(&y, &first)?];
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
fn deterministic_the_judgments_of_pairs_and_sets_replay_to_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 4).await?;
        let [x, y, z] = members::<3>(&scene).await?;
        let first = begun(&scene, &[&x, &y]).await?;
        let (again, _node) = scene.begins(1, "open", &[&x, &y], None, None)?;
        scene.refuses(again, PAIR_REPEATED, "the pair twice").await?;
        let other = begun(&scene, &[&x, &z]).await?;
        scene.applies(scene.leaves(&y, &first)?, "y leaves the first node").await?;
        scene.applies(scene.joins(&y, &other)?, "y joins the second: no pair repeats now").await?;
        let held = scene.log.lock()?.len();
        replays(&lane, &scene, (held.checked_sub(2).ok_or_else(|| Failure::overflow("the place of the act before the last"))?, held.checked_sub(1).ok_or_else(|| Failure::overflow("the place of the last act"))?)).await
    })
}

#[test]
fn ssot_the_rules_in_force_are_what_the_wall_declaration_rows_rebuild_and_what_the_writer_judges() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 2).await?;
        let held = carried(&lane, &scene.writer).await?;
        let mut groups = Vec::new();
        for each in &held {
            let row = each.row(scene.writer.wall(), base::id::issue());
            if row.name() == crate::fixture::GROUP {
                groups.push(crate::fixture::stored_membership(row.held().class().number(), row.name(), row.version(), &row.held().encoded())?);
            }
        }
        let [only] = groups.as_slice() else { return Err(Failure::unequal("the versions of the node kind the wall's acts carry, the one it moved to", &1, &groups)) };
        if only.version() != 2 || only.body().pairs() != Pairs::Once || only.body().duplicates() != Duplicates::Allowed {
            return Err(Failure::unequal("the version the rows rebuild, its pairs and its duplicates", &(2, Pairs::Once, Duplicates::Allowed), &(only.version(), only.body().pairs(), only.body().duplicates())));
        }
        let [x, y] = members::<2>(&scene).await?;
        let _first = begun(&scene, &[&x, &y]).await?;
        let (again, _node) = scene.begins(1, "open", &[&x, &y], None, None)?;
        scene.refuses(again, PAIR_REPEATED, "the writer judges the rule the rows rebuild").await
    })
}

#[test]
fn connected_a_node_begun_by_no_started_member_and_a_join_to_no_node_are_refused_and_recorded() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 2).await?;
        let [x] = members::<1>(&scene).await?;
        let unstarted = scene.member("a", 1)?;
        let (begin, _node) = scene.begins(1, "open", &[&unstarted], None, None)?;
        let before = imaged(&lane, &scene).await?.headers.len();
        refused_with(&scene, begin, "JG1024", "a node begun by a member no act started").await?;
        let (_unused, nowhere) = scene.begins(1, "open", &[&x], None, None)?;
        refused_with(&scene, scene.joins(&x, &nowhere)?, "JG1023", "a join to a node no act began").await?;
        let after = imaged(&lane, &scene).await?.headers.len();
        // A refusal is a transaction.
        let least = before.checked_add(2).ok_or_else(|| Failure::overflow("the count of headers"))?;
        if after >= least { Ok(()) } else { Err(Failure::unequal("the headers after two refusals, at least two more than before", &least, &after)) }
    })
}

#[test]
fn enforced_a_repeated_pair_is_refused_on_every_path_that_makes_it() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let one = scene(&lane, 2).await?;
        let [x, y, z] = members::<3>(&one).await?;
        let _first = begun(&one, &[&x, &y]).await?;
        let (by_begin, _node) = one.begins(1, "open", &[&x, &y], None, None)?;
        one.refuses(by_begin, PAIR_REPEATED, "by a node begun").await?;
        let other = begun(&one, &[&x, &z]).await?;
        one.refuses(one.joins(&y, &other)?, PAIR_REPEATED, "by a join").await?;
        let alone = begun(&one, &[&z]).await?;
        let both = one.world.command("joins two members", Vec::new())?.joining(&x, &alone).joining(&y, &alone);
        one.refuses(both, PAIR_REPEATED, "by two joins of one act").await
    })
}

#[test]
fn atomic_an_act_with_a_good_join_and_a_join_that_repeats_a_pair_writes_neither() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 2).await?;
        let [x, y, z, w] = members::<4>(&scene).await?;
        let _held = begun(&scene, &[&x, &y]).await?;
        let other = begun(&scene, &[&x, &z]).await?;
        let before = imaged(&lane, &scene).await?;
        let both = scene.world.command("joins two members", Vec::new())?.joining(&w, &other).joining(&y, &other);
        scene.refuses(both, PAIR_REPEATED, "a good join and a repeating one in one act").await?;
        let after = imaged(&lane, &scene).await?;
        node_rows_equal(&before, &after)
    })
}

#[test]
fn isolated_a_wall_without_the_rule_is_not_judged_by_the_rule_of_another_wall() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (strict, loose) = (scene(&lane, 4).await?, scene(&lane, 1).await?);
        let [x, y] = members::<2>(&strict).await?;
        let _held = begun(&strict, &[&x, &y]).await?;
        let before = imaged(&lane, &strict).await?;
        let [p, q] = members::<2>(&loose).await?;
        let _first = begun(&loose, &[&p, &q]).await?;
        let _again = begun(&loose, &[&p, &q]).await?;
        let after = imaged(&lane, &strict).await?;
        kept(&before, &after)?;
        if before.memberships == after.memberships { Ok(()) } else { Err(Failure::unequal("this wall's membership rows after the other wall's acts", &before.memberships, &after.memberships)) }
    })
}

#[test]
fn concurrent_two_joins_that_together_repeat_a_pair_give_one_winner_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 2).await?;
        for round in 1..=20_usize {
            let [x, y] = members::<2>(&scene).await?;
            let (one, two) = (begun(&scene, &[&x]).await?, begun(&scene, &[&x]).await?);
            let got = together(&scene.writer, scene.joins(&y, &one)?, scene.joins(&y, &two)?).await?;
            one_wins(&got, REPEATED).map_err(|failure| failure.within(&round))?;
        }
        Ok(())
    })
}

#[test]
fn audited_a_refused_pair_names_its_agent_reason_and_cause() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 2).await?;
        let [x, y] = members::<2>(&scene).await?;
        let _held = begun(&scene, &[&x, &y]).await?;
        let (again, _node) = scene.begins(1, "open", &[&x, &y], None, None)?;
        scene.refuses(again, PAIR_REPEATED, "the pair twice").await?;
        let found = audit(&lane, &scene.writer).await?;
        let begins: Vec<&Audit> = found.iter().filter(|each| each.reason == "begins a node").collect();
        let named = begins.iter().all(|each| each.agent == scene.world.agent && !each.action.is_nil());
        if begins.len() == 2 && begins.iter().filter(|each| each.refusal == Some(REPEATED)).count() == 1 && named { Ok(()) } else { Err(Failure::unequal("the audit of the begins", "two acts of the agent, one refused JG1233", &begins)) }
    })
}

#[test]
fn load_a_join_under_pair_uniqueness_as_the_wall_holds_more_nodes() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = scene(&lane, 4).await?;
        let mut figures = Vec::new();
        let mut made = 0_usize;
        for target in [10_usize, 50, 100, 200] {
            while made < target {
                let [p, q, r] = members::<3>(&scene).await?;
                let _node = begun(&scene, &[&p, &q, &r]).await?;
                made += 1;
            }
            let [first, second] = members::<2>(&scene).await?;
            let node = begun(&scene, &[&first]).await?;
            made += 1;
            let begun_at = Instant::now();
            scene.applies(scene.joins(&second, &node)?, "a join").await?;
            figures.push((made, begun_at.elapsed().as_millis()));
        }
        let image = imaged(&lane, &scene).await?;
        support::say!("load figures, a join under pair uniqueness and no duplicates with N nodes (nodes, milliseconds): {figures:?}; rows {:?}", sizes(&image));
        Ok(())
    })
}
