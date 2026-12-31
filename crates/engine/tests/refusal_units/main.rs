//! The first refusal of a move records the units that block it, and every answer of it reads them from the record (founder, 2026-12-28:
//! "ok."; design.md 4.7: "the refusal names each one"): the first answer, a retry whatever the wall holds since, a restart and a replay
//! name the same units with the same suggestions, and the determinism check makes the stored rows again. Each check runs on databases of
//! its own on the server `DATABASE_URL` names; no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

mod bytes;
mod log;
mod scene;

use base::id::Uuid;
use base::mark::Read;
use engine::kind_rules::suggest::Suggestion;
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::refusal_units::seal_row::RefusalSealRow;
use engine::refusal_units::seal_names::RefusalSealColumn;
use engine::refusal_units::{RefusalUnitColumn, RefusalUnitRow};
use engine::writer::Clock;
use fixture::lane::{connect, recorded, rows};
use fixture::outcome::{ok, refused, run};
use scene::{MOVE, Stuck, retried, stepping};
use seal::publish::Publication;
use support::failure::{Failure, none, same};

#[test]
fn deterministic_a_retry_names_the_stored_units_whatever_the_wall_holds_since_and_after_a_restart() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let (world, writer) = (&stuck.founded.world, &stuck.founded.writer);
        let asked = stuck.moving()?;
        let first = refused(writer.apply(asked.clone()).await, &MOVE, "the move")?;
        let named: Vec<Uuid> = first.named().suggestions().iter().map(Suggestion::unit).collect();
        same("the units the first refusal names", &named, &stuck.sold)?;
        retried(writer, &asked, &first, "a retry of a wall that stands as it did").await?;
        for unit in &stuck.sold {
            ok(writer.apply(stepping(world, *unit, "open")?).await, "a listing is open again")?;
        }
        retried(writer, &asked, &first, "a retry once no unit breaks the version").await?;
        ok(writer.apply(stuck.moving()?).await, "the move once no unit breaks the version")?;
        retried(writer, &asked, &first, "a retry once the wall holds the version").await?;
        // The record alone gives the same outcome: what a replay's clock is made of.
        let record = Record::read(&stuck.lane.walls, writer).await?;
        let act = record.acts().iter().find(|act| act.id() == first.transaction()).ok_or_else(|| Failure::missing("act of the refusal", &first.transaction()))?;
        same("the outcome the record gives", &act.outcome(), &Outcome::Refused(first.clone()))?;
        let Stuck { lane, founded, .. } = stuck;
        let header = recorded(&lane.walls, &founded.writer).await?;
        let _unheard = founded.writer.close().await?;
        let walls = connect(&lane.url, 16, lane.keys.clone()).await?;
        let reopened = walls.open(&header, Clock::System).await?;
        retried(&reopened, &asked, &first, "a retry after a restart").await
    })
}

#[test]
fn deterministic_the_check_makes_the_stored_units_again_and_the_replayed_wall_names_them() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let writer = &stuck.founded.writer;
        let asked = stuck.moving()?;
        let first = refused(writer.apply(asked.clone()).await, &MOVE, "the move")?;
        let stored: Vec<RefusalUnitRow<Read>> = rows(&stuck.lane.walls, writer, RefusalUnitColumn::Table).await?;
        let held: Vec<(Uuid, i64, Suggestion)> = lined(&stored);
        let want: Vec<(Uuid, i64, Suggestion)> = first.suggestions().iter().zip(1_i64..).map(|(suggestion, line)| (first.transaction(), line, suggestion.clone())).collect();
        same("the rows stored, one a unit named, in the order it is named", &held, &want)?;
        none("what the seal finds", stuck.lane.walls.verify(writer, &Publication::Nothing).await?.findings())?;
        let second = stuck.lane.sharing().await?;
        let record = Record::read(&stuck.lane.walls, writer).await?;
        none("what the determinism check finds", &Box::pin(record.check(&second.walls)).await?)?;
        let header = recorded(&stuck.lane.walls, writer).await?;
        let replayed = connect(&second.url, 16, second.keys.clone()).await?;
        let again = replayed.open(&header, Clock::System).await?;
        let made: Vec<RefusalUnitRow<Read>> = rows(&replayed, &again, RefusalUnitColumn::Table).await?;
        same("the rows the check made", &lined(&made), &held)?;
        let sealed: Vec<RefusalSealRow<Read>> = rows(&stuck.lane.walls, writer, RefusalSealColumn::Table).await?;
        same("the refusals the log seals", &sealed.iter().map(RefusalSealRow::tx).collect::<Vec<_>>(), &vec![first.transaction()])?;
        let resealed: Vec<RefusalSealRow<Read>> = rows(&replayed, &again, RefusalSealColumn::Table).await?;
        same("the log the check made", &resealed, &sealed)?;
        retried(&again, &asked, &first, "the refusal on the replayed wall").await
    })
}

/// What each row holds, in the order of the lines.
fn lined(rows: &[RefusalUnitRow<Read>]) -> Vec<(Uuid, i64, Suggestion)> {
    let mut held: Vec<(Uuid, i64, Suggestion)> = rows.iter().map(|row| (row.tx(), row.line(), row.suggestion().clone())).collect();
    held.sort_by_key(|(_tx, line, _suggestion)| *line);
    held
}
