//! Replay in commit order on a second database (core-rules.md bar 2): the same commands, at the recorded times, give the same
//! outcomes and the same rows; the same commands with two of them swapped must differ, or the check cannot see order.

use crate::common::{self, Image};
use crate::scene::Scene;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::writer::Clock;
use support::failure::Failure;

/// The scene's wall run on `list`, then replayed on a second database in the same order: 0 differences in outcomes and rows.
/// Returns how many commands ran and how many applied.
pub(crate) async fn same_in_order(scene: &Scene, list: &[Command]) -> Result<(usize, usize), Failure> {
    same_in_order_after(scene, list, std::time::Duration::ZERO).await
}

/// As `same_in_order`, with the replay started `pause` after the first run ended: the replayer's own clock is then later than every
/// time the first run recorded, and a replay that read its own clock instead of the recorded one would differ.
pub(crate) async fn same_in_order_after(scene: &Scene, list: &[Command], pause: std::time::Duration) -> Result<(usize, usize), Failure> {
    let (outcomes, image, facts) = first_run(scene, list).await?;
    tokio::time::sleep(pause).await;
    let applied = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
    let by = common::recorded(&scene.lane.walls, &scene.writer).await?;
    let second = scene.lane.sharing().await?;
    let again = second.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
    let mut replayed = vec![scene.world.founded()?];
    for command in list {
        replayed.push(again.apply(command.clone()).await?);
    }
    if outcomes != replayed {
        return Err(Failure::unequal("the outcomes of the replay", &outcomes, &replayed));
    }
    let rows = (common::image(&second.walls, &again).await?, scene.fact_rows(&again).await?);
    let first = (image, facts);
    if first == rows { Ok((outcomes.len(), applied)) } else { Err(Failure::unequal("the rows of the replay", &first, &rows)) }
}

/// The scene's wall run on `list`, then the same commands with the two at `left` and `right` swapped on a third database, at the
/// same recorded times: the outcomes must differ, or the check could not tell an order from none.
pub(crate) async fn swapped_differs(scene: &Scene, list: &[Command], left: usize, right: usize) -> Result<(), Failure> {
    let (outcomes, _image, _facts) = first_run(scene, list).await?;
    let by = common::recorded(&scene.lane.walls, &scene.writer).await?;
    let third = scene.lane.sharing().await?;
    let again = third.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
    let mut order: Vec<Command> = list.to_vec();
    order.swap(left, right);
    let mut swapped = vec![scene.world.founded()?];
    for command in &order {
        swapped.push(again.apply(command.clone()).await?);
    }
    if outcomes == swapped { Err(Failure::unequal("the outcomes of the swapped order, or the check cannot see order", "outcomes other than the first run's", &swapped)) } else { Ok(()) }
}

/// What a run of `list` on a scene's wall left: its outcomes (the founding act first) and every row it reads back.
pub(crate) async fn first_run(scene: &Scene, list: &[Command]) -> Result<(Vec<Outcome>, Image, Vec<String>), Failure> {
    let mut outcomes = vec![scene.world.founded()?];
    for command in list {
        outcomes.push(scene.writer.apply(command.clone()).await?);
    }
    let image = common::image(&scene.lane.walls, &scene.writer).await?;
    Ok((outcomes, image, scene.fact_rows(&scene.writer).await?))
}
