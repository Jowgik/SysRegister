//! Replay in commit order on a second database (core-rules.md bar 2): the same commands, at the recorded times, give the same
//! outcomes and the same rows; the same commands with two of them swapped must differ, or the check cannot see order.

use crate::common::{self, Failure, Image};
use crate::scene::Scene;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::writer::Clock;

/// What a run of `list` on a scene's wall left: its outcomes (the founding act first) and every row it reads back.
async fn first_run(scene: &Scene, list: &[Command]) -> Result<(Vec<Outcome>, Image), Failure> {
    let mut outcomes = vec![scene.world.founded()?];
    for command in list {
        outcomes.push(scene.writer.apply(command.clone()).await?);
    }
    let image = common::image(&scene.lane.walls, &scene.writer).await?;
    Ok((outcomes, image))
}

/// The scene's wall run on `list`, then replayed on a second database in the same order: 0 differences in outcomes and rows.
/// Returns how many commands ran and how many applied.
pub(crate) async fn same_in_order(scene: &Scene, list: &[Command]) -> Result<(usize, usize), Failure> {
    let (outcomes, image) = first_run(scene, list).await?;
    let applied = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
    let by = common::recorded(&scene.lane.walls, &scene.writer).await?;
    let second = scene.lane.sharing().await?;
    let again = second.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
    let mut replayed = vec![scene.world.founded()?];
    for command in list {
        replayed.push(again.apply(command.clone()).await?);
    }
    if outcomes != replayed {
        return Err(Failure::unequal("the replay's answers to the acts of the first run", &outcomes, &replayed));
    }
    let left = common::image(&second.walls, &again).await?;
    if image == left { Ok((outcomes.len(), applied)) } else { Err(Failure::unequal("the rows the replay holds, those of the first run", &image, &left)) }
}

/// The scene's wall run on `list`, then the same commands with the two at `left` and `right` swapped on a third database, at the
/// same recorded times: the outcomes must differ, or the check could not tell an order from none.
pub(crate) async fn swapped_differs(scene: &Scene, list: &[Command], left: usize, right: usize) -> Result<(), Failure> {
    let (outcomes, _image) = first_run(scene, list).await?;
    let by = common::recorded(&scene.lane.walls, &scene.writer).await?;
    let third = scene.lane.sharing().await?;
    let again = third.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
    let mut order: Vec<Command> = list.to_vec();
    order.swap(left, right);
    let mut swapped = vec![scene.world.founded()?];
    for command in &order {
        swapped.push(again.apply(command.clone()).await?);
    }
    if outcomes == swapped { Err(Failure::unequal("the outcomes of the swapped order, so the check sees order", "outcomes other than the first run's", &swapped)) } else { Ok(()) }
}
