//! Adversarial (2026-11-14), the transaction atom attacked through the net of its paths (design.md section 5; core-rules.md
//! bar 5): a net one past the range of an amount, above zero or below it, is one class, refused by one code.

use crate::common::{Mounting as _, World, denied, ok, one, run};
use base::id::Uuid;
use engine::cause::Cause;
use engine::writer::Writer;
use record::refusal::Refusal as RecordRefusal;
use support::failure::Failure;

/// A unit started with nothing: no path names it yet. It may hold, and may owe when `owe`.
async fn empty(world: &World, writer: &Writer, owe: bool) -> Result<Uuid, Failure> {
    let starting = world.valued_starting(World::sides(owe, true))?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started with nothing")?;
    Ok(starting.unit())
}

#[test]
fn correct_a_net_one_past_the_range_is_refused_by_one_code_whichever_side_of_zero_it_falls() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let (x, y, taker) = (empty(&world, &writer, true).await?, empty(&world, &writer, true).await?, empty(&world, &writer, false).await?);
        denied(
            writer.apply(world.command("one past the highest", vec![world.path(i64::MAX, x, taker)?, world.path(1, y, taker)?])?).await,
            &Cause::Record(RecordRefusal::AmountOverflow),
            "a net of the most and one into a unit",
        )?;
        let (giver, a, b) = (empty(&world, &writer, true).await?, empty(&world, &writer, false).await?, empty(&world, &writer, false).await?);
        denied(
            writer.apply(world.command("one past the lowest", vec![world.path(i64::MAX, giver, a)?, world.path(1, giver, b)?])?).await,
            &Cause::Record(RecordRefusal::AmountOverflow),
            "a net of the most and one out of a unit",
        )
    })
}
