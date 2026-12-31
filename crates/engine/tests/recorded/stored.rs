//! The bars of the record of commands: a stored command is the command, whole, with its act (bar: deterministic, section 9); a
//! stored command re-run gives the same rows and roots; a stored row changed outside the engine is a finding with its act and is
//! never overwritten; recovery reproduces every hash. Each refusal is beside its good case. A tampering is done as a superuser,
//! outside the engine, with statements sea-query builds.

use crate::common::{Lane, RecordedWorld, World, founded, path, run};
use record::state::VersionRow;
use engine::refusal::Refusal;
use support::failure::Failure;
use store::record::state::VersionColumn;
use store::stored::Cell;
use engine::bind::Param;
use engine::command::{Changing, Command};
use engine::recorded::row::CommandColumn;
use engine::recorded::{Difference, Finding, Record};
use engine::read::Read;
use engine::wall_path::PathColumn;
use engine::writer::{Clock, Writer};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use sqlx::postgres::{PgPool, PgPoolOptions};
use seal::verify::Report;
pub(crate) use fixture::shared::{id_is};

/// The place of the first act that holds a path: the founding, the declarations, the moves to the two kinds, the treasury and the start of a
/// come before it.
const FIRST_PATH: usize = 6;

/// Commands whose outcomes differ: a start, a change, an overdraw the unit's sides refuse, a move and a fact.
async fn scenario(world: &World) -> Result<Vec<Command>, Failure> {
    let (tight, open) = (world.kind_of(World::sides(false, true))?, world.kind_of(World::sides(true, true))?);
    let ((start_a, a), (start_b, b)) = (world.starting_under(tight.clone())?, world.starting_under(open.clone())?);
    let covers = world.covers()?;
    Ok(vec![
        world.bootstrap()?.into(),
        world.moves_by(&tight, &covers, "moves to the kind that holds").await?,
        world.moves_by(&open, &covers, "moves to the kind that owes and holds").await?,
        world.opens_treasury()?,
        world.starts(&start_a)?,
        world.change(&a, 100)?,
        world.starts(&start_b)?,
        world.change(&a, -300)?,
        world.command("a sale", vec![path(world.measure, 5, &a, &b)?, path(world.measure, -5, &b, &a)?])?,
        world.command("states a fact", Vec::new())?.changing(Changing::new(b.unit).stating(world.fact("renamed")?)),
    ])
}

/// A wall founded and run through its writer, with every command the writer was sent after the founding.
struct Scene {
    world: World,
    lane: Lane,
    writer: Writer,
    sent: Vec<Command>,
}

async fn built() -> Result<Scene, Failure> {
    let mut world = World::new();
    let (lane, writer) = founded(&mut world, Clock::System).await?;
    let sent = scenario(&world).await?;
    for command in &sent {
        let _outcome = writer.apply(command.clone()).await?;
    }
    Ok(Scene { world, lane, writer, sent })
}

impl Scene {
    async fn record(&self) -> Result<Record, Failure> {
        Ok(Record::read(&self.lane.walls, &self.writer).await?)
    }

    /// The commands the wall's acts were made by, the founding first.
    fn all(&self) -> Result<Vec<Command>, Failure> {
        let mut all = vec![self.world.founding()?];
        all.extend(self.sent.iter().cloned());
        Ok(all)
    }

    async fn rerun(&self, record: &Record) -> Result<Vec<Finding>, Failure> {
        let other = self.lane.sharing().await?;
        Ok(record.check(&other.walls).await?)
    }

    async fn tamper(&self, statement: &mut sea_query::UpdateStatement) -> Result<(), Failure> {
        let pool: PgPool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        if done.rows_affected() == 0 { Err(Failure::missing("row the tampering touched", &sql)) } else { Ok(()) }
    }
}

impl Scene {
    /// The seal's verification of the wall, as `Walls::verify` gives it.
    async fn verified(&self) -> Result<Report<Refusal>, Failure> {
        Ok(self.lane.walls.verify(&self.writer, &Publication::Nothing).await?)
    }

    /// The row of the command of the act at `place` removed outside the engine; the act's number in the wall is returned.
    async fn remove_command(&self, place: usize) -> Result<i64, Failure> {
        let record = self.record().await?;
        let act = record.acts().get(place).ok_or_else(|| Failure::missing("act at this place", &place))?;
        let pool: PgPool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await?;
        let (sql, values) = Query::delete()
            .from_table(CommandColumn::Table)
            .and_where(Expr::col(CommandColumn::Tx).eq(id_is(act.id())))
            .build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        if done.rows_affected() == 1 { Ok(act.sequence()) } else { Err(Failure::unequal("the rows the removal touched", &1_i32, &done.rows_affected()).within(&sql)) }
    }
}

#[test]
fn deterministic_every_act_holds_the_command_that_made_it_whole_and_it_reads_back_as_it_was() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let all = scene.all()?;
        if record.acts().len() != all.len() {
            return Err(Failure::unequal("the acts, one for every command here", &all.len(), &record.acts().len()));
        }
        for (act, command) in record.acts().iter().zip(&all) {
            let held = act.stored().map_err(|unkept| Failure::from(Refusal::from(unkept)).within(&act.id()))?;
            if held != Command::encode(command)?.as_slice() {
                return Err(Failure::unequal("the bytes the act holds, its command's", command, &held).within(&act.id()));
            }
            let again = Command::decode(held)?;
            if Command::encode(&again)? != held {
                return Err(Failure::unequal("the act's command read back as it was", command, &again).within(&act.id()));
            }
            if again.transaction() != act.id() {
                return Err(Failure::unequal("the transaction a stored command names, its act", &act.id(), &again.transaction()));
            }
        }
        // The refusal beside it: bytes that stop short, or go on, are no command.
        let first = record.acts().first().into_iter().flat_map(|act| act.stored()).next().ok_or_else(|| Failure::missing("act that holds a command", "the record"))?;
        let short = first.len().checked_sub(1).and_then(|most| first.get(..most)).ok_or_else(|| Failure::missing("byte to cut", first))?;
        let mut long = first.to_vec();
        long.push(0);
        if Command::decode(short).is_ok() || Command::decode(&long).is_ok() {
            return Err(Failure::unequal("bytes that stop short, or go on", &"no command", &"a command read of them"));
        }
        Ok(())
    })
}

#[test]
fn deterministic_a_stored_command_run_again_gives_the_same_rows_and_roots() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let found = scene.rerun(&record).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::unequal("a clean wall run again", &"no difference", &found)) }
    })
}

#[test]
fn deterministic_a_version_changed_outside_the_engine_is_a_finding_with_its_act() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let versions: Vec<VersionRow<base::mark::Read>> = scene.lane.walls.select(&scene.writer, &Read::<VersionRow<base::mark::Read>>::of()?).await?;
        let version = versions.last().ok_or_else(|| Failure::missing("version", &versions))?;
        scene
            .tamper(
                Query::update()
                    .table(VersionColumn::Table)
                    .value(VersionColumn::Leaf, Expr::val(Cell::Leaf([9_u8; 32]).value()))
                    .and_where(Expr::col(VersionColumn::Tx).eq(id_is(version.tx())))
                    .and_where(Expr::col(VersionColumn::Unit).eq(id_is(version.unit()))),
            )
            .await?;
        let found = scene.rerun(&scene.record().await?).await?;
        let named = found
            .iter()
            .any(|finding| finding.act() == version.tx() && matches!(finding.difference(), Difference::Version { unit, stored, .. } if *unit == version.unit() && *stored == [9_u8; 32]));
        if named && found.iter().all(|finding| finding.act() == version.tx()) { Ok(()) } else { Err(Failure::unequal("the one finding, the changed version's act", &version.tx(), &found)) }
    })
}

#[test]
fn deterministic_a_command_changed_outside_the_engine_is_a_finding_with_its_act_and_the_row_stays_as_found() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let act = record.acts().get(3).ok_or_else(|| Failure::missing("fourth act", "the record"))?;
        let held = act.stored().map_err(Refusal::from)?;
        let cut = held.len().checked_sub(3).and_then(|most| held.get(..most)).ok_or_else(|| Failure::missing("three bytes to cut", held))?.to_vec();
        scene
            .tamper(
                Query::update()
                    .table(CommandColumn::Table)
                    .value(CommandColumn::Command, Expr::val(Cell::Bytes(cut.clone()).value()))
                    .and_where(Expr::col(CommandColumn::Tx).eq(id_is(act.id()))),
            )
            .await?;
        let tampered = scene.record().await?;
        let found = scene.rerun(&tampered).await?;
        let named = found.iter().any(|finding| finding.act() == act.id() && matches!(finding.difference(), Difference::Unreadable(_)));
        let kept = tampered.acts().get(3).into_iter().flat_map(|again| again.stored()).next() == Some(cut.as_slice());
        if named && kept { Ok(()) } else { Err(Failure::unequal("an unreadable command named with its act, and its row kept as found", &(act.id(), true), &(&found, kept))) }
    })
}

#[test]
fn deterministic_recovery_applies_the_stored_changes_and_reproduces_every_path() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let (recovery, found) = record.recover()?;
        // The units the wall holds: the first agent, the treasury and the two the scenario starts.
        if !found.is_empty() || recovery.acts() != record.acts().len() || recovery.units() != 4 {
            return Err(Failure::unequal("the units, acts and findings of a clean wall's recovery", &(4, record.acts().len(), "none"), &(recovery.units(), recovery.acts(), &found)));
        }
        // The refusal beside it: the path an act changed, changed outside the engine, is named with its act.
        let act = record.acts().get(FIRST_PATH).ok_or_else(|| Failure::missing("act of a path at this place", &FIRST_PATH))?.id();
        scene
            .tamper(
                Query::update()
                    .table(PathColumn::Table)
                    .value(PathColumn::Hash, Expr::val(Cell::Leaf([7_u8; 32]).value()))
                    .and_where(Expr::col(PathColumn::Tx).eq(id_is(act))),
            )
            .await?;
        let (_again, named) = scene.record().await?.recover()?;
        if named.len() == 1 && named.iter().all(|finding| finding.act() == act && matches!(finding.difference(), Difference::Path { .. })) {
            Ok(())
        } else {
            Err(Failure::unequal("a changed path, named once with its act", &act, &named))
        }
    })
}

#[test]
fn audited_a_command_row_removed_or_changed_outside_the_engine_is_named_by_the_seal_with_its_commit_and_table() -> Result<(), Failure> {
    run(async {
        // The clean wall beside it: its commands are sealed and the seal names nothing.
        let scene = built().await?;
        let clean = scene.verified().await?;
        if !clean.findings().is_empty() {
            return Err(Failure::unequal("what the seal names of a clean wall", &"nothing", clean.findings()));
        }
        // A command row removed alone: the commit that wrote it, in the commands table, and nothing else.
        let scene = built().await?;
        let commit = scene.remove_command(3).await?;
        let found = scene.verified().await?;
        if found.findings() != [seal::verify::Finding::<Refusal>::RowRemoved { commit, table: SealTable::Commands }] {
            return Err(Failure::unequal("a removed command row, named alone with its commit", &commit, found.findings()));
        }
        // A command row changed alone: its bytes cut short, named changed with its commit.
        let scene = built().await?;
        let record = scene.record().await?;
        let act = record.acts().get(3).ok_or_else(|| Failure::missing("fourth act", "the record"))?;
        let held = act.stored().map_err(Refusal::from)?;
        let cut = held.len().checked_sub(3).and_then(|most| held.get(..most)).ok_or_else(|| Failure::missing("three bytes to cut", held))?.to_vec();
        scene
            .tamper(
                Query::update()
                    .table(CommandColumn::Table)
                    .value(CommandColumn::Command, Expr::val(Cell::Bytes(cut).value()))
                    .and_where(Expr::col(CommandColumn::Tx).eq(id_is(act.id()))),
            )
            .await?;
        let found = scene.verified().await?;
        if found.findings() == [seal::verify::Finding::<Refusal>::RowChanged { commit: act.sequence(), table: SealTable::Commands }] {
            Ok(())
        } else {
            Err(Failure::unequal("a changed command row, named alone with its commit", &act.sequence(), found.findings()))
        }
    })
}
