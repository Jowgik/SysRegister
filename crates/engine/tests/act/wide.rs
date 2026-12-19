//! 65,600 units, timed (the founder, 2026-11-13: "over an hour? not acceptable"), sent as acts within the ceilings of one act,
//! one after another without waiting, so the writer decides them in batches (Decided 2026-11-15e, 1: "the four tests of one
//! wide act send the same units as acts within the ceilings, in one batch, still applied or refused whole"): every act is
//! applied whole, every unit is held, and the time of all of them, from the first command built to the last act applied, is
//! printed. The bound is a ceiling, not a target: acts whose cost grows faster than their units fail it.

use crate::common::{ActWorld, World, count, found, lane, ok, queued, denied, run, shown};
use crate::split::{acts_of, changes_of, sent, starts_of};
use action::operation::Operation;
use base::id;
use engine::cause::Cause;
use engine::command::Changing;
use record::refusal::Refusal as RecordRefusal;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use std::time::{Duration, Instant};

const UNITS: usize = 65_600;
const CEILING: Duration = Duration::from_secs(120);

#[test]
fn atomic_65600_units_as_acts_within_the_ceilings_are_each_applied_whole_within_the_time_ceiling() -> Result<(), String> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &[Operation::Declare, Operation::Start]).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let before = count(&lane.walls, &wall.writer, store::record::start::StartColumn::Table).await?;
        let sizes = acts_of(UNITS)?;
        let began = Instant::now();
        let made = queued(&wall.world, &wall.writer, &sizes).await?;
        let took = began.elapsed();
        println!("{UNITS} units in {} acts took {took:?}", made.len());
        if made.len() != sizes.len() {
            return Err(format!("{} acts applied, not {}", made.len(), sizes.len()));
        }
        let held = count(&lane.walls, &wall.writer, store::record::start::StartColumn::Table).await? - before;
        if held != i64::try_from(UNITS).map_err(crate::common::shown)? {
            return Err(format!("{held} units started, not {UNITS}"));
        }
        if took > CEILING {
            return Err(format!("{UNITS} units in {} acts took {took:?}, over the ceiling {CEILING:?}", made.len()));
        }
        Ok(())
    })
}

/// The round of `bars/wide.rs` (65,600 units started, then changed, then changed again beside a unit nobody started) sent as
/// acts within the ceilings in one batch each (Decided 2026-11-15e, 1: "still applied or refused whole"): every act of the
/// start and of the change is applied whole; in the third batch the one act naming the stranger is refused whole, none of its
/// units gets a version, and every other act is applied.
#[test]
fn atomic_65600_units_started_and_changed_as_acts_in_one_batch_are_each_applied_whole_and_the_act_naming_a_stranger_is_refused_whole() -> Result<(), String> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &[Operation::Declare, Operation::Start, Operation::State]).await?;
        let (world, writer) = (&wall.world, &wall.writer);
        ok(writer.apply(world.bootstrap()?).await, "declare")?;
        let starts_before = count(&lane.walls, writer, StartColumn::Table).await?;
        let versions_before = count(&lane.walls, writer, VersionColumn::Table).await?;
        let sizes = acts_of(UNITS)?;
        let (starts, units) = starts_of(world, &sizes)?;
        for got in sent(writer, starts).await? {
            ok(got, "a start act")?;
        }
        let started = count(&lane.walls, writer, StartColumn::Table).await? - starts_before;
        if started != i64::try_from(UNITS).map_err(shown)? {
            return Err(format!("{started} units started, not {UNITS}"));
        }
        for got in sent(writer, changes_of(world, &units, &sizes, "a new name")?).await? {
            ok(got, "a change act")?;
        }
        let versions = count(&lane.walls, writer, VersionColumn::Table).await? - versions_before;
        let twice = i64::try_from(UNITS.checked_mul(2).ok_or("units past usize")?).map_err(shown)?;
        if versions != twice {
            return Err(format!("{versions} versions written by the start and the change, not {twice}"));
        }
        // The first act names the stranger beside 199 started units, so it stays within the fact ceiling; the rest are as before.
        let first = sizes.first().copied().ok_or("no act")?;
        let mut strays = Vec::with_capacity(sizes.len());
        for command in changes_of(world, units.get(1..first).ok_or("no unit")?, &[first.checked_sub(1).ok_or("an act of no unit")?], "a third name")? {
            strays.push(command.changing(Changing::new(id::issue()).stating(world.fact("nobody")?)));
        }
        strays.extend(changes_of(world, units.get(first..).ok_or("no unit")?, sizes.get(1..).ok_or("no act")?, "a third name")?);
        let mut outcomes = sent(writer, strays).await?.into_iter();
        denied(outcomes.next().ok_or("no outcome")?, Cause::Record(RecordRefusal::UnitUnknown), "the act naming a stranger")?;
        for got in outcomes {
            ok(got, "an act beside the refused one")?;
        }
        let after = count(&lane.walls, writer, VersionColumn::Table).await? - versions_before;
        let applied_beside = i64::try_from(UNITS.checked_sub(sizes.first().copied().ok_or("no act")?).ok_or("units")?).map_err(shown)?;
        let want = twice.checked_add(applied_beside).ok_or("versions past i64")?;
        if after != want {
            return Err(format!("{after} versions after the third batch, not {want}: the refused act wrote, or an applied one did not"));
        }
        Ok(())
    })
}
