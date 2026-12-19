//! Fault 1: a refused move names every unit and node that blocks it, in the outcome the writer's turn returns for it. A move nothing
//! blocks is applied and names none. A refusal read back from the record (the repeat row of the same refusal) holds the cause only and
//! names none: its blockers are asked of `Writer::blocking`.

use crate::common::{applied, refused, run, shown};
use crate::fixture::{MEMBER, STAGE, nth, staged, versions_of};
use crate::scene::{GROUP, Names, Scene};
use base::id::Uuid;
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use unit::membership::{Count, Direction, Membership};
use unit::records::Sensitivity;

fn moves_breaking() -> Cause {
    Cause::Kind(Rule::MoveBreaksUnit)
}

fn sorted(mut ids: Vec<Uuid>) -> Vec<Uuid> {
    ids.sort();
    ids
}

/// A node kind: an open node holds at least `least` active members.
fn group_of(names: &Names, least: Count) -> Result<Membership, String> {
    Membership::stating(names.node_state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active", "idle"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", least, Count::any()))
        .and_then(|stating| stating.rule("open", "idle", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)
        .map_err(shown)
}

#[test]
fn correct_fault1_a_refused_move_names_every_unit_that_blocks_it_and_a_move_nothing_blocks_names_none() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let bodies = [staged(&scene.names, &["open", "closed"])?, staged(&scene.names, &["open", "closed", "s2"])?, staged(&scene.names, &["open", "closed"])?, staged(&scene.names, &["open", "closed", "s2"])?];
        let versions = versions_of(&scene, STAGE, &bodies).await?;
        scene.take(nth(&versions, 2)?).await?;
        let mut units = Vec::new();
        for _each in 0..3 {
            units.push(scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?.unit());
        }
        let _free = scene.stood(nth(&versions, 2)?, &["open", "closed"]).await?;
        let blocked = refused(scene.writer.apply(scene.moving(nth(&versions, 3)?)?).await, moves_breaking(), "version 3 drops s2 while three units are in it")?;
        let asked = scene.writer.blocking(scene.carried_moved(scene.pwriter.wall(), nth(&versions, 3)?)?, base::id::issue(), 0).await.map_err(shown)?;
        let free = applied(scene.writer.apply(scene.moving(nth(&versions, 4)?)?).await, "version 4 names s2 again")?;
        println!("[correct_fault1] the refusal names {} of {} blocking units; Writer::blocking names {}; the applied move {}", blocked.blockers().len(), units.len(), asked.len(), free.transaction());
        if blocked.blockers() == sorted(units.clone()) && asked == blocked.blockers() { Ok(()) } else { Err(format!("the refusal names {:?} for {units:?}", blocked.blockers())) }
    })
}

#[test]
fn correct_fault1_a_refused_move_of_a_node_kind_names_every_node_that_blocks_it() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let groups = [group_of(&scene.names, Count::any())?, group_of(&scene.names, Count::at_least(2))?];
        let member = scene.hold(MEMBER, staged(&scene.names, &["active", "idle"])?).await?;
        let versions = versions_of(&scene, GROUP, &groups).await?;
        scene.take(nth(&versions, 1)?).await?;
        let (a, b, c, d) = (scene.member(&member).await?, scene.member(&member).await?, scene.member(&member).await?, scene.member(&member).await?);
        let _two = scene.begun(1, &[&a, &b]).await?;
        let one = scene.begun(1, &[&c]).await?;
        let other = scene.begun(1, &[&d]).await?;
        let blocked = refused(scene.writer.apply(scene.moving(nth(&versions, 2)?)?).await, moves_breaking(), "a node of one member under a version that wants two")?;
        println!("[correct_fault1] the refusal names the {} nodes of one member", blocked.blockers().len());
        if blocked.blockers() == sorted(vec![one, other]) { Ok(()) } else { Err(format!("the refusal names {:?} for {one} and {other}", blocked.blockers())) }
    })
}

#[test]
fn immutable_fault1_the_same_refusal_asked_again_is_recorded_by_its_repeat_row_and_names_none() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let bodies = [staged(&scene.names, &["open", "closed"])?, staged(&scene.names, &["open", "closed", "s2"])?, staged(&scene.names, &["open", "closed"])?];
        let versions = versions_of(&scene, STAGE, &bodies).await?;
        scene.take(nth(&versions, 2)?).await?;
        let blocking = scene.stood(nth(&versions, 2)?, &["open", "closed", "s2"]).await?.unit();
        let first = refused(scene.writer.apply(scene.moving(nth(&versions, 3)?)?).await, moves_breaking(), "the first refusal")?;
        let again = scene.writer.apply(scene.moving(nth(&versions, 3)?)?).await.map_err(shown)?;
        let first_names = first.blockers().to_vec();
        match &again {
            Outcome::Repeated(done) => {
                println!("[immutable_fault1] the repeat of the refusal {} names none; the first named {}", done.first(), first_names.len());
                if done.cause() == moves_breaking() && first_names == [blocking] { Ok(()) } else { Err(format!("the repeat {again:?}; the first refusal named {first_names:?} for {blocking}")) }
            }
            Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Unproven(_) => Err(format!("the same refusal asked again: want Repeated, got {again:?}")),
        }
    })
}
