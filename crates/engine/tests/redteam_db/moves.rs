//! Compatibility and correctness at a kind version's move (promise 12 and 5; design.md 4.7: "a move, or a new version, is refused
//! while any unit or node breaks it, and the refusal names each one"; founder-rulings.md, 2026-11-18: "even a removal must be
//! compatible"). A developer of a wall holds a valid key and asks the wall to move to the next version of a kind; the project, whose
//! declaration is sealed, offers a version that tightens, drops or removes something a unit of the wall stands on. Each move has its
//! good case beside it: a wall of the same kind with no unit in the way moves to the same version, so a refusal cannot be a refusal
//! of every move.

use crate::rig::{Attrs, Kept, Rig, held, pair, run, shown};
use base::id::Uuid;
use engine::command::Starting;
use record::value::{Permit, Sides};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};

/// A kind of units that hold value in each of `measures` and may owe or not as `owe` says.
fn ledger(attrs: &Attrs, owe: Permit, measures: &[Uuid]) -> Result<Entity, String> {
    let mut body = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.valued(Sides::declare(owe, Permit::Allowed));
    for measure in measures {
        body = body.measuring(*measure).map_err(shown)?;
    }
    Ok(body)
}

/// A unit of `kept` in `state`, not yet started.
fn unit_of(kept: &Kept<Entity>, attrs: &Attrs, state: &str) -> Result<Starting, String> {
    Ok(Starting::of_version(&kept.version).map_err(shown)?.stating(attrs.stated(state)?))
}

#[test]
fn immutable_a_wall_that_skipped_to_the_third_version_of_a_kind_never_moves_to_the_second_or_back_to_the_third() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let bodies = vec![ledger(&attrs, Permit::Allowed, &[attrs.measure])?, ledger(&attrs, Permit::Refused, &[attrs.measure])?, ledger(&attrs, Permit::Allowed, &[attrs.measure])?];
        let mut chain = rig.declares("ledger", bodies).await?.into_iter();
        let (Some(first), Some(second), Some(third)) = (chain.next(), chain.next(), chain.next()) else {
            return Err(String::from("a kind of three versions was declared with fewer"));
        };
        wall.does(wall.moves_to(&first)?, "the wall moves to version 1").await?;
        wall.does(wall.moves_to(&third)?, "the wall skips to version 3: no unit stands in the way").await?;
        wall.refuses(wall.moves_to(&second)?, "JG1254", "WON: a wall that holds version 3 moved back to version 2").await?;
        wall.refuses(wall.moves_to(&third)?, "JG1254", "WON: a wall that holds version 3 moved to version 3 again").await?;
        wall.refuses(wall.moves_to(&first)?, "JG1254", "WON: a wall that holds version 3 moved back to version 1").await?;
        rig.audit(wall).await
    })
}

#[test]
fn compatible_a_move_to_a_node_kind_that_tightens_a_count_names_the_node_standing_over_it() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let (first, second) = pair(rig.declares("crew", vec![Rig::team_body(&attrs, 2)?, Rig::team_body(&attrs, 1)?]).await?)?;
        let control = &rig.b;
        control.does(control.moves_to(&first)?, "the control wall moves to the crew of two").await?;
        let alone = rig.stock("alone", 1)?;
        control.does(control.command("starts a stock")?.starting(alone.clone()), "a stock of the control wall").await?;
        let (begin_alone, _alone_node) = rig.begins(control, &first, &[&alone], "open")?;
        control.does(begin_alone, "a crew of one draft member").await?;
        control.does(control.moves_to(&second)?, "the control wall moves to the crew of one, the crew holding one").await?;
        wall.does(wall.moves_to(&first)?, "the wall moves to the crew of two").await?;
        let (one, two) = (rig.stock("one", 1)?, rig.stock("two", 2)?);
        wall.does(wall.command("starts two stocks")?.starting(one.clone()).starting(two.clone()), "two stocks").await?;
        let (begin, node) = rig.begins(wall, &first, &[&one, &two], "open")?;
        wall.does(begin, "a crew of two draft members").await?;
        let attack = wall.writer.apply(wall.moves_to(&second)?).await;
        let refused = held(attack, "JG1259", "WON: the wall moved to the crew of one while a crew of two draft members stands")?.ok_or_else(|| String::from("the first refusal of the move came back as a repeat"))?;
        if refused.blockers() != [node.id()] {
            return Err(format!("the refusal names {:?} as the blockers, want the one crew {}", refused.blockers(), node.id()));
        }
        rig.audit(wall).await
    })
}

#[test]
fn compatible_a_move_that_removes_a_state_names_every_unit_standing_in_it_and_holds_the_wall_on_its_version() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let staged = Entity::new(attrs.state, "draft", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.then("draft", "open")).and_then(|body| body.then("open", "closed")).map_err(shown)?;
        let opened = Entity::new(attrs.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.then("open", "closed")).map_err(shown)?;
        let (first, second) = pair(rig.declares("staged", vec![staged, opened]).await?)?;
        wall.does(wall.moves_to(&first)?, "the wall moves to version 1").await?;
        let (one, two, three) = (unit_of(&first, &attrs, "draft")?, unit_of(&first, &attrs, "draft")?, unit_of(&first, &attrs, "draft")?);
        wall.does(wall.command("starts three drafts")?.starting(one.clone()).starting(two.clone()).starting(three.clone()), "three units in draft").await?;
        wall.does(rig.steps(wall, three.unit(), "open")?, "one of them opens").await?;
        let attack = wall.writer.apply(wall.moves_to(&second)?).await;
        let refused = held(attack, "JG1259", "a move to the version that has no draft, two units standing in draft")?.ok_or_else(|| String::from("the first refusal of the move came back as a repeat"))?;
        let mut want = vec![one.unit(), two.unit()];
        want.sort();
        if refused.blockers() != want.as_slice() {
            return Err(format!("the refusal names {:?} as the blockers, want exactly the two units in draft, {want:?}", refused.blockers()));
        }
        let still = wall.writer.blocking(wall.carried_move(&second)?, refused.transaction(), refused.time()).await.map_err(shown)?;
        if still != want {
            return Err(format!("the writer's own read of the blockers is {still:?}, want {want:?}"));
        }
        wall.does(rig.steps(wall, one.unit(), "open")?, "the first draft opens").await?;
        wall.does(rig.steps(wall, two.unit(), "open")?, "the second draft opens").await?;
        wall.does(wall.moves_to(&second)?, "the move, no unit in its way now").await?;
        rig.audit(wall).await
    })
}
