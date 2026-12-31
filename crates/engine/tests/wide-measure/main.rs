//! Measures what wide work costs, sent as acts within the ceilings of one act in one batch (Decided 2026-11-15e, 1: "the four
//! tests of one wide act send the same units as acts within the ceilings, in one batch, still applied or refused whole"): N
//! units started, then changed, then changed again with a unit nobody started named by the first act, then N strangers
//! changed, N doubling from 1,000 to 16,000, the wall time of each phase reachable from outside the engine. Prints a table; it
//! checks no outcome but that each start and change act is applied, the act naming a stranger is refused whole beside acts
//! that apply, and each act of strangers is refused. Run with `--nocapture`.

mod common;
#[path = "../act/split.rs"]
mod split;

use base::id;
use record::refusal::Refusal as RecordRefusal;
use engine::cause::Cause;
use action::operation::Operation;
use common::{MeasureWorld, World, denied, found, lane, ok, run};
use engine::command::Changing;
use split::{acts_of, changes_of, sent, starts_of};
use std::time::Instant;
use support::failure::Failure;

#[test]
fn measure_wide_work_sent_as_acts() -> Result<(), Failure> {
    run(async {
        for width in widths()? {
            let world = World::new();
            let lane = lane().await?;
            let wall = found(&lane, world, &[Operation::Declare, Operation::Start, Operation::State]).await?;
            let (world, writer) = (wall.world, wall.writer);
            ok(writer.apply(world.bootstrap()?).await, "declare")?;
            let sizes = acts_of(width)?;

            let built = Instant::now();
            let (starts, units) = starts_of(&world, &sizes)?;
            let build_start = built.elapsed();
            let clock = Instant::now();
            for got in sent(&writer, starts).await? {
                ok(got, "a start act")?;
            }
            let apply_start = clock.elapsed();

            let built = Instant::now();
            let changes = changes_of(&world, &units, &sizes, "a new name")?;
            let build_change = built.elapsed();
            let clock = Instant::now();
            for got in sent(&writer, changes).await? {
                ok(got, "a change act")?;
            }
            let apply_change = clock.elapsed();

            // The first act names a stranger beside one unit fewer than it held, so it stays within the fact ceiling.
            let built = Instant::now();
            let first = sizes.first().copied().ok_or_else(|| Failure::missing("a first act", &sizes))?;
            let mut strays = Vec::with_capacity(sizes.len());
            for command in changes_of(&world, units.get(1..first).ok_or_else(|| Failure::missing("the units of the first act but its first", &(first, units.len())))?, &[first.checked_sub(1).ok_or_else(|| Failure::overflow("an act of no unit"))?], "a third name")? {
                strays.push(command.changing(Changing::new(id::issue()).stating(world.fact("nobody")?)));
            }
            strays.extend(changes_of(&world, units.get(first..).ok_or_else(|| Failure::missing("the units after the first act", &(first, units.len())))?, sizes.get(1..).ok_or_else(|| Failure::missing("the acts after the first", &sizes))?, "a third name")?);
            let build_stray = built.elapsed();
            let clock = Instant::now();
            let mut outcomes = sent(&writer, strays).await?.into_iter();
            denied(outcomes.next().ok_or_else(|| Failure::missing("the outcome of the first act", "the outcomes of the acts sent"))?, &Cause::Record(RecordRefusal::UnitUnknown), "the act naming a stranger")?;
            for got in outcomes {
                ok(got, "an act beside the refused one")?;
            }
            let apply_stray = clock.elapsed();

            // N changes, each naming a unit nobody started, as acts: each act is refused at its first unit, so the time is what
            // the plan spends on the acts' own shape.
            let strangers: Vec<id::Uuid> = (0..width).map(|_n| id::issue()).collect();
            let unknown = changes_of(&world, &strangers, &sizes, "nobody")?;
            let clock = Instant::now();
            for got in sent(&writer, unknown).await? {
                denied(got, &Cause::Record(RecordRefusal::UnitUnknown), "an act of strangers")?;
            }
            let apply_unknown = clock.elapsed();

            support::say!(
                "N={width:6} acts={:4} build_start={:8.3}s apply_start={:8.3}s | build_change={:8.3}s apply_change={:8.3}s | build_stray={:8.3}s apply_stray={:8.3}s | apply_unknown={:8.3}s",
                sizes.len(),
                build_start.as_secs_f64(),
                apply_start.as_secs_f64(),
                build_change.as_secs_f64(),
                apply_change.as_secs_f64(),
                build_stray.as_secs_f64(),
                apply_stray.as_secs_f64(),
                apply_unknown.as_secs_f64()
            );
        }
        Ok(())
    })
}

/// The widths to measure: the ones `WIDTHS` names, comma apart, or 1,000 doubling to 16,000 when it is not set.
fn widths() -> Result<Vec<usize>, Failure> {
    match std::env::var("WIDTHS") {
        Ok(named) => named.split(',').map(|width| width.trim().parse::<usize>().map_err(|failed| Failure::from(failed).within(&("WIDTHS", width)))).collect(),
        Err(std::env::VarError::NotPresent) => Ok(vec![1_000, 2_000, 4_000, 8_000, 16_000]),
        Err(unread) => Err(Failure::variable("WIDTHS", unread)),
    }
}

#[test]
fn measure_a_start_stating_an_attribute_its_kind_does_not_describe_is_refused_beside_the_start_of_the_described_ones() -> Result<(), Failure> {
    // The strict side of the world's agent kind (JG1205), small: it measures nothing, it holds the setup of the measure to the rule.
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &[Operation::Declare, Operation::Start]).await?;
        let (world, writer) = (wall.world, wall.writer);
        let stranger = id::issue();
        let declared = engine::declaration::fact::FactDeclaration::parse(&stranger.to_string(), &World::any_text())?;
        ok(writer.apply(world.bootstrap()?.declaring(engine::command::Declare::Fact(declared))).await, "declare")?;
        let (starts, _units) = starts_of(&world, &[2])?;
        for got in sent(&writer, starts).await? {
            ok(got, "the good case: a start act of the described attributes")?;
        }
        let value = base::fact::FactValue::text(base::text::parse("a stranger")?)?;
        let other = engine::command::Starting::of_version(&world.agent_kind()?)?.stating(world.active()?).stating(engine::command::FactAsk::new(stranger, value, record::fact::Stance::Assert));
        let cause = Cause::Kind(engine::kind_rules::refusal::Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        let outcome = writer.apply(world.command("a start stating the stranger", Vec::new())?.starting(other)).await;
        denied(outcome, &cause, "a start stating an attribute its kind does not describe")
    })
}
