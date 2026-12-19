//! The job of several acts (docs/design.md section 6; founder-rulings.md, 2026-11-29: "B. but make sure they keep
//! promise", "ok"): the caller sequences the acts, each is applied whole or refused whole, a refusal is kept as its own
//! recorded outcome, the acts before it stand, and no act after the first that is not applied is applied. A repair is a new
//! act.

use crate::common::{ActWorld, World, count, found, lane, ok, rows, run, shown};
use action::operation::Operation;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Command, Declare, FactAsk};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::refusal::Rule as KindRule;
use engine::outcome::Outcome;
use engine::writer::job::JobOutcome;
use record::fact::Stance;
use store::record::start::StartColumn;
use store::transaction::Column as TransactionColumn;
use unit::refusal::Refusal as UnitRefusal;

/// Every operation the act tests' wall grants.
const ALL: [Operation; 4] = [Operation::Declare, Operation::Start, Operation::Join, Operation::Leave];

/// A start that the kind refuses: it states an attribute the wall declares but its kind does not describe (JG1205).
fn refused_start(world: &World, stranger: Uuid) -> Result<(Command, Uuid), String> {
    let starting = world.starting()?;
    let unit = starting.unit();
    let value = base::fact::FactValue::text(base::text::parse("a stranger").map_err(shown)?).map_err(shown)?;
    let stating = starting.stating(FactAsk::new(stranger, value, Stance::Assert));
    Ok((world.starts(&stating)?, unit))
}

/// The cause a start meeting an attribute its kind does not describe is refused with.
fn not_in_kind() -> Cause {
    Cause::Kind(KindRule::Unit(UnitRefusal::AttributeNotInKind))
}

/// The stopped act must be a recorded refusal for stating an attribute its kind does not describe, matched with no wildcard arm.
fn must_refuse_not_in_kind(stopped: &Outcome, what: &str) -> Result<(), String> {
    match stopped {
        Outcome::Refused(done) if done.cause() == not_in_kind() => Ok(()),
        Outcome::Refused(done) => Err(format!("{what}: refused, but not as not in kind: {:?}", done.cause())),
        Outcome::Applied(_) => Err(format!("{what}: applied, not refused")),
        Outcome::Repeated(done) => Err(format!("{what}: repeated, not refused: {:?}", done.cause())),
        Outcome::Unproven(refusal) => Err(format!("{what}: unproven, not refused: {refusal:?}")),
    }
}

#[test]
fn whole_a_jobs_second_act_is_refused_and_the_first_act_stands() -> Result<(), String> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        let stranger = base::id::issue();
        let declared = FactDeclaration::parse(&stranger.to_string(), &World::any_text()).map_err(shown)?;
        ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(declared))).await, "declare the stranger attribute")?;
        let starts_before = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        let held_before = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let kept = wall.world.starting()?;
        let kept_unit = kept.unit();
        let (refused, refused_unit) = refused_start(&wall.world, stranger)?;
        let job = wall.writer.job(vec![wall.world.starts(&kept)?, refused]).await.map_err(shown)?;
        match job {
            JobOutcome::Stopped { applied, stopped } => {
                if applied.len() != 1 {
                    return Err(format!("want one act standing before the stop, got {applied:?}"));
                }
                must_refuse_not_in_kind(&stopped, "the second act of the job")?;
            }
            JobOutcome::Whole(outcomes) => return Err(format!("the refused second act was applied, not stopped: {outcomes:?}")),
        }
        let starts: Vec<record::start::Start<base::mark::Read>> = rows(&lane.walls, &wall.writer, StartColumn::Table).await?;
        if !starts.iter().any(|row| row.unit() == kept_unit) {
            return Err(String::from("the first act of the job did not stand"));
        }
        if starts.iter().any(|row| row.unit() == refused_unit) {
            return Err(String::from("the refused second act wrote a unit"));
        }
        let starts_after = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        let want = starts_before.checked_add(1).ok_or("a count past i64")?;
        if starts_after != want {
            return Err(format!("{starts_after} start rows, not {want}: the first act stands and the second writes none"));
        }
        let held_after = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let want_held = held_before.checked_add(2).ok_or("a count past i64")?;
        if held_after != want_held {
            return Err(format!("{held_after} transactions, not {want_held}: the applied first act and the second act's recorded refusal"));
        }
        Ok(())
    })
}

#[test]
fn whole_no_act_of_a_job_is_applied_when_its_first_act_is_refused() -> Result<(), String> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        let stranger = base::id::issue();
        let declared = FactDeclaration::parse(&stranger.to_string(), &World::any_text()).map_err(shown)?;
        ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(declared))).await, "declare the stranger attribute")?;
        let starts_before = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        let held_before = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let (refused, refused_unit) = refused_start(&wall.world, stranger)?;
        let later = wall.world.starting()?;
        let later_unit = later.unit();
        let job = wall.writer.job(vec![refused, wall.world.starts(&later)?]).await.map_err(shown)?;
        match job {
            JobOutcome::Stopped { applied, stopped } => {
                if !applied.is_empty() {
                    return Err(format!("an act stood before a refused first act: {applied:?}"));
                }
                must_refuse_not_in_kind(&stopped, "the first act of the job")?;
            }
            JobOutcome::Whole(outcomes) => return Err(format!("the refused first act applied, not stopped: {outcomes:?}")),
        }
        let starts: Vec<record::start::Start<base::mark::Read>> = rows(&lane.walls, &wall.writer, StartColumn::Table).await?;
        if starts.iter().any(|row| row.unit() == refused_unit || row.unit() == later_unit) {
            return Err(String::from("an act of the job applied after its first act was refused"));
        }
        let starts_after = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        if starts_after != starts_before {
            return Err(format!("{starts_after} start rows, not {starts_before}: no act applies on a refusal of the first"));
        }
        let held_after = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let want_held = held_before.checked_add(1).ok_or("a count past i64")?;
        if held_after != want_held {
            return Err(format!("{held_after} transactions, not {want_held}: only the first act's recorded refusal, the second never sent"));
        }
        Ok(())
    })
}
