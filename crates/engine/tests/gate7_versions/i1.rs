//! Item 1: a developer's kinds are held once in the project; each wall takes a version by its own sealed move act holding the whole
//! version (design.md 4.7; founder-rulings.md#atoms-and-units, 2026-11-18: "1. yes 2. whole version 3. yes"). The project is a wall
//! of its own: its acts declare a version, and a business wall's act moves to it, both carrying the version whole as six facts of
//! the act's action (`engine::kind_rules::carried`).

use crate::common::{applied, denied, ok, refused, run, trigger_of, triggers};
use crate::fixture::{STAGE, declared_versions_of, nth, staged, versions_of};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{Scene, carry, sensitive_as_stored};
use base::fact::FactValue;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::ActFact;
use engine::kind_rules::carried::{Act, Carried};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use tokio::sync::Barrier;
use unit::records::Entity;
use unit::shelf::{Shelf, Version};
use unit::transactions::Transaction;
use engine::kind_rules::kinds::HeldKind;

fn cause(rule: Rule) -> Cause {
    Cause::Kind(rule)
}

/// Two states, so a version names a state to leave and one to reach.
fn two(scene: &Scene) -> Result<Entity, Failure> {
    staged(&scene.names, &["open", "closed"])
}

/// `count` versions of the kind `STAGE`, each of two states.
fn chain(scene: &Scene, count: usize) -> Result<Vec<Version<Entity>>, Failure> {
    let body = two(scene)?;
    versions_of(scene, STAGE, &vec![body; count])
}

/// As `chain`, and the project declares each version, sealed for the moves to it.
async fn declared_chain(scene: &Scene, count: usize) -> Result<Vec<Version<Entity>>, Failure> {
    let body = two(scene)?;
    declared_versions_of(scene, STAGE, &vec![body; count]).await
}

/// The identity of a carried version: its name, number and body.
fn key(each: &Carried) -> (String, i64, Vec<u8>) {
    let row = each.row(Uuid::nil(), Uuid::nil());
    (row.name().to_owned(), row.version(), row.held().encoded())
}

#[test]
fn immutable_i1_a_declared_version_is_never_edited_and_a_copy_changed_around_the_engine_is_named_by_the_seal_in_both_walls() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 2)?;
        let first = nth(&versions, 1)?;
        scene.declare(first).await?;
        scene.take(first).await?;
        let (on_project, on_wall) = (scene.findings(&scene.pwriter).await?, scene.findings(&scene.writer).await?);
        if on_project != 0 || on_wall != 0 {
            return Err(Failure::unequal("the findings of the clean project and the clean wall", &(0_usize, 0_usize), &(on_project, on_wall)));
        }
        let before = (scene.fact_rows(&scene.pwriter).await?, scene.fact_rows(&scene.writer).await?);
        let other_body = staged(&scene.names, &["open", "closed", "s2"])?;
        let edited = Shelf::<Entity>::of(scene.pwriter.wall()).declared(STAGE, other_body)?.1;
        denied(scene.pwriter.apply(scene.declaring(&edited)?).await, &cause(Rule::VersionRepeated), "version 1 declared again with another body")?;
        denied(scene.pwriter.apply(scene.declaring(first)?).await, &cause(Rule::VersionRepeated), "version 1 declared again as it was")?;
        let after = (scene.fact_rows(&scene.pwriter).await?, scene.fact_rows(&scene.writer).await?);
        if before != after {
            return Err(Failure::unequal("the action fact rows around the refused re-declarations", &before, &after));
        }
        let [_act, _project, _name, _version, _class, body] = support::project::carried_attributes()?;
        let (in_project, in_wall) = (scene.forge_act_fact(&scene.pwriter, body).await?, scene.forge_act_fact(&scene.writer, body).await?);
        let project = scene.report(&scene.pwriter).await?;
        let wall = scene.report(&scene.writer).await?;
        // The acts whose action carried version 1's body (its founding act and the declaring, respectively moving, act) state it
        // in their action facts; the body changed, so each commit names the action fact table and the action row whose leaf covers it.
        let mut want_project = Vec::new();
        for commit in [1_i64, 2] {
            want_project.push(Finding::RowChanged { commit, table: SealTable::ActionFacts });
            want_project.push(Finding::RowChanged { commit, table: SealTable::Actions });
        }
        let mut want_wall = Vec::new();
        for commit in [1_i64, 3] {
            want_wall.push(Finding::RowChanged { commit, table: SealTable::ActionFacts });
            want_wall.push(Finding::RowChanged { commit, table: SealTable::Actions });
        }
        support::say!("[immutable_i1] the body of the copy changed around the engine: project {in_project} rows, findings {:?}; wall {in_wall} rows, findings {:?}", project.findings(), wall.findings());
        if in_project >= 1 && in_wall >= 1 && project.findings() == want_project.as_slice() && wall.findings() == want_wall.as_slice() { Ok(()) } else { Err(Failure::unequal("the rows touched and the seal's findings, of the project and of the wall", &(("1 or more", &want_project), ("1 or more", &want_wall)), &((in_project, project.findings()), (in_wall, wall.findings())))) }
    })
}

#[test]
fn deterministic_i1_the_project_and_a_wall_replay_to_the_same_rows_and_a_swapped_order_differs() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let versions = chain(&scene, 3)?;
        let project = scene.of_project();
        let declared: Vec<_> = (1..=3).map(|number| nth(&versions, number).and_then(|version| scene.declaring(version))).collect::<Result<_, _>>()?;
        let mut list = declared.clone();
        list.push(scene.declaring(nth(&versions, 1)?)?);
        let (ran, kept) = same_in_order(&project, &list).await?;
        support::say!("[deterministic_i1] the project replayed {ran} acts, {kept} applied (3 declarations and the founding; the repeat of version 1 refused), 0 differences");
        if (ran, kept) != (5, 4) {
            return Err(Failure::unequal("the acts the project ran and applied", &(5_usize, 4_usize), &(ran, kept)));
        }
        let wall = Scene::bare().await?;
        let again = declared_chain(&wall, 3).await?;
        let moves = vec![wall.setup()?.into(), wall.moving(nth(&again, 1)?)?, wall.moving(nth(&again, 3)?)?, wall.moving(nth(&again, 2)?)?];
        let (ran, kept) = same_in_order(&wall, &moves).await?;
        support::say!("[deterministic_i1] a wall replayed {ran} acts, {kept} applied (the founding, the attributes, a move to 1 and a skip to 3; the move to 2 below 3 refused), 0 differences");
        if (ran, kept) != (5, 4) {
            return Err(Failure::unequal("the acts the wall ran and applied", &(5_usize, 4_usize), &(ran, kept)));
        }
        let order = Scene::bare().await?;
        let versions = chain(&order, 3)?;
        let two_declarations = vec![order.declaring(nth(&versions, 1)?)?, order.declaring(nth(&versions, 2)?)?, order.declaring(nth(&versions, 3)?)?];
        swapped_differs(&order.of_project(), &two_declarations, 1, 2).await?;
        let walled = Scene::bare().await?;
        let versions = declared_chain(&walled, 3).await?;
        let moves = vec![walled.setup()?.into(), walled.moving(nth(&versions, 1)?)?, walled.moving(nth(&versions, 3)?)?];
        swapped_differs(&walled, &moves, 1, 2).await
    })
}

#[test]
fn ssot_i1_a_version_is_declared_once_in_the_project_and_each_wall_holds_its_own_whole_copy_of_that_one() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let other = scene.sibling().await?;
        let versions = chain(&scene, 2)?;
        for version in &versions {
            scene.declare(version).await?;
        }
        let declared_before = scene.carried_of(&scene.pwriter, STAGE).await?.len();
        scene.take(nth(&versions, 2)?).await?;
        other.take(nth(&versions, 1)?).await?;
        other.take(nth(&versions, 2)?).await?;
        let declared_after = scene.carried_of(&scene.pwriter, STAGE).await?.len();
        let in_project: Vec<_> = scene.carried_of(&scene.pwriter, STAGE).await?.iter().filter(|each| each.act() == Act::Declared).map(key).collect();
        let one: Vec<_> = scene.carried_of(&scene.writer, STAGE).await?.iter().filter(|each| each.act() == Act::Moved).map(key).collect();
        let two: Vec<_> = other.carried_of(&other.writer, STAGE).await?.iter().filter(|each| each.act() == Act::Moved).map(key).collect();
        let want = key(&scene.carried_moved(scene.pwriter.wall(), nth(&versions, 2)?)?);
        let whole = crate::scene::stored_entity(nth(&versions, 2)?.class().number(), &want.0, want.1, &want.2)?;
        support::say!("[ssot_i1] the project declared {} versions ({declared_before} acts before the walls moved, {declared_after} after); wall one holds {} move acts, wall two {}; each copy equals the project's version 2 byte for byte: {}", in_project.len(), one.len(), two.len(), one.contains(&want) && two.contains(&want));
        if declared_before == declared_after && in_project.len() == 2 && one == [want.clone()] && two.len() == 2 && two.contains(&want) && in_project.contains(&want) && &whole == nth(&versions, 2)? { Ok(()) } else { Err(Failure::unequal("the project's declarations unchanged at 2, wall one's one copy and wall two's two, each holding version 2 whole", &(declared_before, &want), &(declared_after, &in_project, &one, &two, &whole))) }
    })
}

#[test]
fn connected_i1_a_wall_move_traces_to_the_project_act_that_declared_it_and_names_no_project_that_declared_nothing() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 2)?;
        for version in &versions {
            scene.declare(version).await?;
            scene.take(version).await?;
        }
        let moved = scene.carried_of(&scene.writer, STAGE).await?;
        let declared = scene.carried_of(&scene.pwriter, STAGE).await?;
        let mut traced = true;
        for each in moved.iter().filter(|each| each.act() == Act::Moved) {
            let wanted = key(each);
            let mut found = false;
            for up in declared.iter().filter(|up| up.act() == Act::Declared) {
                found = found || key(up) == wanted;
            }
            traced = traced && found && each.project() == scene.pwriter.wall();
        }
        support::say!("[connected_i1] every move act of the wall traces to a declaring act of its project: {traced}");
        if !traced {
            return Err(Failure::missing("declaring act in the project of every move act of the wall", &(&moved, &declared)));
        }
        let stranger = chain(&scene, 3)?;
        let nobody = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0777);
        let outcome = scene.writer.apply(carry(&scene.world, &scene.carried_moved_by(nobody, nth(&stranger, 3)?, scene.sealed.of(nth(&versions, 2)?)?)?)?).await;
        let took = matches!(outcome, Ok(Outcome::Applied(_)));
        support::say!("[connected_i1] a move naming project {nobody} (no wall) and version 3 (declared by no one): {}", if took { "applied" } else { "refused" });
        if took {
            Err(Failure::unequal("the outcome of a move of a version no project declared, naming a project no wall has", "refused", &outcome))
        } else {
            Ok(())
        }
    })
}

#[test]
fn correct_i1_the_project_numbers_a_kind_one_by_one_and_the_wall_holds_the_whole_version_it_took() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 3)?;
        scene.declare(nth(&versions, 1)?).await?;
        denied(scene.pwriter.apply(scene.declaring(nth(&versions, 1)?)?).await, &cause(Rule::VersionRepeated), "version 1 declared twice")?;
        denied(scene.pwriter.apply(scene.declaring(nth(&versions, 3)?)?).await, &cause(Rule::VersionNotNext), "version 3 declared before 2")?;
        let changed = Shelf::<Transaction>::of(scene.pwriter.wall()).declared(STAGE, Transaction::allowing(&[unit::transactions::Effect::Fact], &[])?)?.1;
        denied(scene.pwriter.apply(scene.declaring(&changed)?).await, &cause(Rule::ClassChanged), "a kind of another class under the same name")?;
        scene.declare(nth(&versions, 2)?).await?;
        scene.take(nth(&versions, 2)?).await?;
        let copies = scene.carried_of(&scene.writer, STAGE).await?;
        let whole = copies.iter().filter(|each| each.act() == Act::Moved).map(key).map(|(name, version, body)| crate::scene::stored_entity(nth(&versions, 2)?.class().number(), &name, version, &body)).collect::<Result<Vec<_>, _>>()?;
        support::say!("[correct_i1] the wall's move act holds version 2 whole: {} copy, equal to the declared version: {}", whole.len(), whole.first() == Some(nth(&versions, 2)?));
        if whole.len() == 1 && whole.first() == Some(nth(&versions, 2)?) { Ok(()) } else { Err(Failure::unequal("the copies the wall holds, the declared version 2 alone", &[nth(&versions, 2)?], &whole)) }
    })
}

#[test]
fn enforced_i1_a_move_that_carries_less_than_a_whole_version_or_another_class_is_refused_with_its_code() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = declared_chain(&scene, 1).await?;
        let first = nth(&versions, 1)?;
        let [act, project, name, version, class, body] = support::project::carried_attributes()?;
        let whole = scene.carried_moved(scene.pwriter.wall(), first)?;
        let before = scene.fact_rows(&scene.writer).await?.len();
        let only_the_mark = scene.world.command("carries part of a version", Vec::new())?.action_stating(ActFact::new(act, FactValue::number(Act::Moved.number())));
        denied(scene.writer.apply(only_the_mark).await, &cause(Rule::BodyMalformed), "a move that states one of the six facts")?;
        let mut no_body = scene.world.command("carries part of a version", Vec::new())?;
        for (attribute, value) in [(act, Ok(FactValue::number(Act::Moved.number()))), (project, FactValue::text(scene.pwriter.wall().to_string())), (name, FactValue::text(STAGE))] {
            no_body = no_body.action_stating(ActFact::new(attribute, value?));
        }
        denied(scene.writer.apply(no_body).await, &cause(Rule::BodyMalformed), "a move that states three of the six facts")?;
        let mut other_class = scene.world.command("carries a version of a class no crate names", Vec::new())?;
        for (attribute, value) in [
            (act, Ok(FactValue::number(Act::Moved.number()))),
            (project, FactValue::text(scene.pwriter.wall().to_string())),
            (name, FactValue::text(STAGE)),
            (version, Ok(FactValue::number(1))),
            (class, Ok(FactValue::number(99))),
            (body, FactValue::bytes(first.encoded())),
        ] {
            other_class = other_class.action_stating(ActFact::new(attribute, value?));
        }
        denied(scene.writer.apply(other_class).await, &cause(Rule::Unit(unit::refusal::Refusal::ClassUnknown)), "a move of class 99")?;
        let mut gibberish = scene.world.command("carries a version that is no body", Vec::new())?;
        for (attribute, value) in [
            (act, Ok(FactValue::number(Act::Moved.number()))),
            (project, FactValue::text(scene.pwriter.wall().to_string())),
            (name, FactValue::text(STAGE)),
            (version, Ok(FactValue::number(1))),
            (class, Ok(FactValue::number(first.class().number()))),
            (body, FactValue::bytes(b"not a body")),
        ] {
            gibberish = gibberish.action_stating(ActFact::new(attribute, value?));
        }
        denied(scene.writer.apply(gibberish).await, &cause(Rule::Unit(unit::refusal::Refusal::Unit(base::refusal::Refusal::BodyMalformed))), "a move whose body is no body")?;
        let after = scene.fact_rows(&scene.writer).await?.len();
        ok(scene.writer.apply(carry(&scene.world, &whole)?).await, "the whole version")?;
        support::say!("[enforced_i1] two partial moves refused with JG1257 and two malformed ones with the kind unit's own codes, {before} to {after} action fact rows; the whole version applied");
        if before == after { Ok(()) } else { Err(Failure::unequal("the action fact rows after the refused moves", &before, &after)) }
    })
}

#[test]
fn atomic_i1_a_move_is_six_facts_written_together_or_none_and_an_act_that_moves_and_does_more_is_refused_whole() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = declared_chain(&scene, 1).await?;
        let first = nth(&versions, 1)?;
        let [act, project, name, ..] = support::project::carried_attributes()?;
        let before = (scene.fact_rows(&scene.writer).await?, scene.held_starts().await?);
        let mut partial = scene.world.command("carries part of a version", Vec::new())?;
        for (attribute, value) in [(act, Ok(FactValue::number(Act::Moved.number()))), (project, FactValue::text(scene.pwriter.wall().to_string())), (name, FactValue::text(STAGE))] {
            partial = partial.action_stating(ActFact::new(attribute, value?));
        }
        denied(scene.writer.apply(partial).await, &cause(Rule::BodyMalformed), "three of the six facts")?;
        let ghost = crate::scene::started(nth(&versions_of(&scene, "ghost", &[staged(&scene.names, &["open", "closed"])?])?, 1)?)?;
        let command = scene.world.delivered(carry(&scene.world, &scene.carried_moved(scene.pwriter.wall(), first)?)?.starting(ghost))?;
        denied(scene.writer.apply(command).await, &cause(Rule::UnitOfNoKindInForce), "a move and a start of a unit whose kind is not held in one act is refused whole")?;
        let after = (scene.fact_rows(&scene.writer).await?, scene.held_starts().await?);
        let still = crate::scene::started(first)?.stating(crate::scene::text(scene.names.state, "open")?);
        denied(scene.writer.apply(scene.starts(&still)?).await, &cause(Rule::UnitOfNoKindInForce), "the version the refused act carried is not in force")?;
        scene.take(first).await?;
        let taken = scene.fact_rows(&scene.writer).await?.len();
        ok(scene.writer.apply(scene.starts(&still)?).await, "the same move alone, then the start")?;
        support::say!("[atomic_i1] action fact rows {} before and {} after two refused acts; {} after the whole move: seven more (the six facts of the version and the project's sealed act it carries)", before.0.len(), after.0.len(), taken);
        if before == after && Some(taken) == before.0.len().checked_add(7) { Ok(()) } else { Err(Failure::unequal("the rows after the refused acts, and seven more action facts after the whole move", &(&before, before.0.len().checked_add(7)), &(&after, Some(taken)))) }
    })
}

#[test]
fn isolated_i1_a_version_one_wall_took_is_not_in_force_in_another_and_each_holds_its_own_move_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let other = scene.sibling().await?;
        let versions = declared_chain(&scene, 2).await?;
        scene.take(nth(&versions, 1)?).await?;
        let start = crate::scene::started(nth(&versions, 1)?)?.stating(crate::scene::text(scene.names.state, "open")?);
        ok(scene.writer.apply(scene.starts(&start)?).await, "the first wall starts a unit of the version it took")?;
        let before = (other.fact_rows(&other.writer).await?, other.held_starts().await?);
        denied(other.writer.apply(other.starts(&start)?).await, &cause(Rule::UnitOfNoKindInForce), "the second wall starts under a version only the first took")?;
        scene.take(nth(&versions, 2)?).await?;
        let after = (other.fact_rows(&other.writer).await?, other.held_starts().await?);
        other.take(nth(&versions, 1)?).await?;
        let (mine, theirs) = (scene.carried_of(&scene.writer, STAGE).await?.len(), other.carried_of(&other.writer, STAGE).await?.len());
        support::say!("[isolated_i1] the second wall refused a start under the first wall's version; rows of the second wall equal after the first moved to 2: {}; move acts: first {mine}, second {theirs}", before == after);
        if before == after && mine == 2 && theirs == 1 { Ok(()) } else { Err(Failure::unequal("the second wall's rows after the first moved, and the move acts of each", &(&before, 2_usize, 1_usize), &(&after, mine, theirs))) }
    })
}

#[test]
fn concurrent_i1_four_callers_race_to_move_a_wall_and_four_to_declare_for_the_project_in_twenty_rounds_each_get_one_outcome() -> Result<(), Failure> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let versions = Arc::new(chain(&scene, 21)?);
        scene.declare(nth(&versions, 1)?).await?;
        scene.take(nth(&versions, 1)?).await?;
        let (mut won, mut lost) = (0_usize, 0_usize);
        for round in 2..=21_usize {
            for projecting in [true, false] {
                let barrier = Arc::new(Barrier::new(4));
                let mut callers = Vec::new();
                for _caller in 0..4_usize {
                    let (scene, versions, barrier) = (Arc::clone(&scene), Arc::clone(&versions), Arc::clone(&barrier));
                    callers.push(tokio::spawn(async move {
                        let next = nth(&versions, round)?;
                        let command = if projecting { scene.declaring(next)? } else { scene.moving(next)? };
                        let _wait = barrier.wait().await;
                        Ok::<_, Failure>(if projecting { scene.pwriter.apply(command).await? } else { scene.writer.apply(command).await? })
                    }));
                }
                let (mut applied_now, mut refused_now) = (0_usize, 0_usize);
                for caller in callers {
                    match caller.await?? {
                        Outcome::Applied(done) => {
                            applied_now = applied_now.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?;
                            if projecting {
                                scene.sealed.sealed(&scene.lane.walls, &scene.pwriter, done.transaction(), nth(&versions, round)?).await?;
                            }
                        }
                        Outcome::Refused(done) if done.cause() == cause(Rule::VersionRepeated) => refused_now = refused_now.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                        Outcome::Repeated(done) if done.cause() == cause(Rule::VersionRepeated) => refused_now = refused_now.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                        other @ (Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => return Err(Failure::unrefused(&cause(Rule::VersionRepeated), &other).within(&("round", round, "projecting", projecting))),
                    }
                }
                if (applied_now, refused_now) != (1, 3) {
                    return Err(Failure::unequal("the callers applied and refused", &(1_usize, 3_usize), &(applied_now, refused_now)).within(&("round", round, "projecting", projecting)));
                }
                won = won.checked_add(applied_now).ok_or_else(|| Failure::overflow("a count"))?;
                lost = lost.checked_add(refused_now).ok_or_else(|| Failure::overflow("a count"))?;
            }
        }
        support::say!("[concurrent_i1] 20 rounds, the project and a wall each raced by 4 callers: {won} applied, {lost} refused with JG1254");
        if (won, lost) == (40, 120) { Ok(()) } else { Err(Failure::unequal("the acts applied and refused over every round", &(40_usize, 120_usize), &(won, lost))) }
    })
}

#[test]
fn audited_i1_a_move_and_a_refused_move_name_their_agent_their_reason_and_their_code() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = declared_chain(&scene, 1).await?;
        let first = nth(&versions, 1)?;
        let done = applied(scene.writer.apply(scene.moving(first)?).await, "the wall moves to version 1")?;
        let no = refused(scene.writer.apply(scene.moving(first)?).await, &cause(Rule::VersionRepeated), "the same move again")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == no.transaction()).ok_or_else(|| Failure::missing("transaction row of the refusal", &(no.transaction(), &headers)))?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(held) => Some(held),
            transaction::outcome::Outcome::Applied => None,
        };
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        for tx in [done.transaction(), no.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger the act names", &(trigger, &held)))?;
            if named.agent() != scene.world.agent {
                return Err(Failure::unequal("the agent an act names, the one that proved it", &scene.world.agent, &named.agent()));
            }
        }
        support::say!("[audited_i1] the move and the refusal name the agent through their trigger; the refusal is a transaction row with its reason {:?} and cause {:?}", header.reason(), recorded.clone().map(|held| held.code()));
        if recorded == Some(cause(Rule::VersionRepeated)) { Ok(()) } else { Err(Failure::unrefused(&cause(Rule::VersionRepeated), &recorded).within("the recorded cause")) }
    })
}

#[test]
fn compile_proof_i1_a_carried_version_is_made_from_a_version_and_a_rule_match_names_every_cause() -> Result<(), Failure> {
    crate::programs::all(
        "i1",
        &[
            ("own", "carried-is-made-from-a-version-compiles.rs"),
            ("own", "carried-is-made-by-its-fields.rs"),
            ("own", "a-move-takes-a-version-not-a-text.rs"),
            ("own", "rule-match-leaves-a-cause-out.rs"),
            ("own", "rule-match-names-every-cause-compiles.rs"),
            ("unit", "kind-version-without-its-shelf.rs"),
            ("unit", "kind-version-declared-by-its-shelf-compiles.rs"),
        ],
    )
}

#[test]
fn load_i1_two_hundred_versions_declared_and_a_wall_moving_through_them_by_every_tenth() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 200)?;
        let began = Instant::now();
        for version in &versions {
            scene.declare(version).await?;
        }
        let declared = began.elapsed().as_millis();
        let began = Instant::now();
        let mut moves = 0_usize;
        for number in (10..=200_usize).step_by(10) {
            scene.take(nth(&versions, number)?).await?;
            moves = moves.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?;
        }
        let move_ms = began.elapsed().as_millis();
        let bytes: usize = versions.iter().map(|version| version.encoded().len()).sum();
        support::say!("[load_i1] 200 declaring acts in {declared} ms; {moves} move acts (each skipping 9 versions) in {move_ms} ms; the copies of the 200 versions hold {bytes} bytes");
        support::say!("[load_i1] local figure only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        Ok(())
    })
}

#[test]
fn private_i1_a_kind_version_copied_into_every_wall_holds_no_unit_value_and_a_fact_it_marks_sensitive_is_stored_as_ciphertext() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let stored = sensitive_as_stored(&scene).await?;
        let copies: Vec<String> = scene.fact_rows(&scene.writer).await?.into_iter().chain(scene.fact_rows(&scene.pwriter).await?).collect();
        let leaked = copies.iter().filter(|row| row.contains("secret name")).count();
        support::say!("[private_i1] the unit's sensitive fact is stored as the plain text: {}; action fact rows of both walls holding it: {leaked}", stored == b"secret name");
        if leaked != 0 {
            return Err(Failure::unequal("the kind copies that hold a unit's value", &0_usize, &leaked));
        }
        if stored == b"secret name" { Err(Failure::unequal("the fact its kind marks Sensitive as the store holds it", "ciphertext (design.md section 10)", "the plain text")) } else { Ok(()) }
    })
}
