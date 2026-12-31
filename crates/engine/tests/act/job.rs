//! The job of several acts (docs/design.md section 6; founder-rulings.md, 2026-11-29: "B. but make sure they keep
//! promise", "ok"): the caller sequences the acts, each is applied whole or refused whole, a refusal is kept as its own
//! recorded outcome, the acts before it stand, and no act after the first that is not applied is applied. A repair is a new
//! act.

use crate::common::{ActWorld, World, count, found, lane, ok, rows, run};
use support::failure::Failure;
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
fn refused_start(world: &World, stranger: Uuid) -> Result<(Command, Uuid), Failure> {
    let starting = world.starting()?;
    let unit = starting.unit();
    let value = base::fact::FactValue::text(base::text::parse("a stranger")?)?;
    let with_fact = starting.stating(FactAsk::new(stranger, value, Stance::Assert));
    Ok((world.starts(&with_fact)?, unit))
}

/// The cause a start meeting an attribute its kind does not describe is refused with.
fn not_in_kind() -> Cause {
    Cause::Kind(KindRule::Unit(UnitRefusal::AttributeNotInKind))
}

/// The stopped act must be a recorded refusal for stating an attribute its kind does not describe, matched with no wildcard arm.
fn must_refuse_not_in_kind(stopped: &Outcome, what: &str) -> Result<(), Failure> {
    match stopped {
        Outcome::Refused(done) if done.cause() == not_in_kind() => Ok(()),
        Outcome::Refused(done) => Err(Failure::unrefused(&not_in_kind(), &done.cause()).within(what)),
        Outcome::Applied(done) => Err(Failure::unrefused(&not_in_kind(), done).within(what)),
        Outcome::Repeated(done) => Err(Failure::unrefused(&not_in_kind(), done).within(what)),
        Outcome::Unproven(refusal) => Err(Failure::unrefused(&not_in_kind(), refusal).within(what)),
    }
}

#[test]
fn whole_a_jobs_second_act_is_refused_and_the_first_act_stands() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        let stranger = base::id::issue();
        let declared = FactDeclaration::parse(&stranger.to_string(), &World::any_text())?;
        ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(declared))).await, "declare the stranger attribute")?;
        let starts_before = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        let held_before = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let kept = wall.world.starting()?;
        let kept_unit = kept.unit();
        let (refused, refused_unit) = refused_start(&wall.world, stranger)?;
        let job = wall.writer.job(vec![wall.world.starts(&kept)?, refused]).await?;
        match job {
            JobOutcome::Stopped { applied, stopped } => {
                if applied.len() != 1 {
                    return Err(Failure::unequal("the acts standing before the stop", &1, &applied));
                }
                must_refuse_not_in_kind(&stopped, "the second act of the job")?;
            }
            JobOutcome::Whole(outcomes) => return Err(Failure::unrefused(&not_in_kind(), &outcomes)),
        }
        let starts: Vec<record::start::Start<base::mark::Read>> = rows(&lane.walls, &wall.writer, StartColumn::Table).await?;
        if !starts.iter().any(|row| row.unit() == kept_unit) {
            return Err(Failure::missing("start of the job's first act", &starts).within(&kept_unit));
        }
        if starts.iter().any(|row| row.unit() == refused_unit) {
            return Err(Failure::unequal("the unit rows of the refused second act", &"none", &refused_unit));
        }
        let starts_after = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        let want = starts_before.checked_add(1).ok_or_else(|| Failure::overflow("a count of rows"))?;
        if starts_after != want {
            return Err(Failure::unequal("the start rows, the first act's and none of the second", &want, &starts_after));
        }
        let held_after = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let want_held = held_before.checked_add(2).ok_or_else(|| Failure::overflow("a count of rows"))?;
        if held_after != want_held {
            return Err(Failure::unequal("the transactions, the applied first act and the second act's recorded refusal", &want_held, &held_after));
        }
        Ok(())
    })
}

#[test]
fn whole_no_act_of_a_job_is_applied_when_its_first_act_is_refused() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        let stranger = base::id::issue();
        let declared = FactDeclaration::parse(&stranger.to_string(), &World::any_text())?;
        ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(declared))).await, "declare the stranger attribute")?;
        let starts_before = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        let held_before = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let (refused, refused_unit) = refused_start(&wall.world, stranger)?;
        let later = wall.world.starting()?;
        let later_unit = later.unit();
        let job = wall.writer.job(vec![refused, wall.world.starts(&later)?]).await?;
        match job {
            JobOutcome::Stopped { applied, stopped } => {
                if !applied.is_empty() {
                    return Err(Failure::standing("the acts before a refused first act", &applied));
                }
                must_refuse_not_in_kind(&stopped, "the first act of the job")?;
            }
            JobOutcome::Whole(outcomes) => return Err(Failure::unrefused(&not_in_kind(), &outcomes)),
        }
        let starts: Vec<record::start::Start<base::mark::Read>> = rows(&lane.walls, &wall.writer, StartColumn::Table).await?;
        if starts.iter().any(|row| row.unit() == refused_unit || row.unit() == later_unit) {
            return Err(Failure::unequal("the unit rows of a job whose first act was refused", &"none", &(refused_unit, later_unit)));
        }
        let starts_after = count(&lane.walls, &wall.writer, StartColumn::Table).await?;
        if starts_after != starts_before {
            return Err(Failure::unequal("the start rows after a refusal of the first act", &starts_before, &starts_after));
        }
        let held_after = count(&lane.walls, &wall.writer, TransactionColumn::Table).await?;
        let want_held = held_before.checked_add(1).ok_or_else(|| Failure::overflow("a count of rows"))?;
        if held_after != want_held {
            return Err(Failure::unequal("the transactions, the first act's recorded refusal alone", &want_held, &held_after));
        }
        Ok(())
    })
}
