//! The bars of the record of commands: a stored command is the command, whole, with its act (bar: deterministic, section 9); a
//! stored command re-run gives the same rows and roots; a stored row changed outside the engine is a finding with its act and is
//! never overwritten; recovery reproduces every hash. Each refusal is beside its good case. A tampering is done as a superuser,
//! outside the engine, with statements sea-query builds.

use crate::common::{Lane, RecordedWorld, World, founded, path, run, shown};
use record::state::VersionRow;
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
async fn scenario(world: &World) -> Result<Vec<Command>, String> {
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

async fn built() -> Result<Scene, String> {
    let mut world = World::new();
    let (lane, writer) = founded(&mut world, Clock::System).await?;
    let sent = scenario(&world).await?;
    for command in &sent {
        let _outcome = writer.apply(command.clone()).await.map_err(shown)?;
    }
    Ok(Scene { world, lane, writer, sent })
}

impl Scene {
    async fn record(&self) -> Result<Record, String> {
        Record::read(&self.lane.walls, &self.writer).await.map_err(shown)
    }

    /// The commands the wall's acts were made by, the founding first.
    fn all(&self) -> Result<Vec<Command>, String> {
        let mut all = vec![self.world.founding()?];
        all.extend(self.sent.iter().cloned());
        Ok(all)
    }

    async fn rerun(&self, record: &Record) -> Result<Vec<Finding>, String> {
        let other = self.lane.sharing().await?;
        record.check(&other.walls).await.map_err(shown)
    }

    async fn tamper(&self, statement: &mut sea_query::UpdateStatement) -> Result<(), String> {
        let pool: PgPool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await.map_err(shown)?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&pool).await.map_err(shown)?;
        if done.rows_affected() == 0 { Err(format!("the tampering touched no row: {sql}")) } else { Ok(()) }
    }
}

impl Scene {
    /// The seal's verification of the wall, as `Walls::verify` gives it.
    async fn verified(&self) -> Result<Report<engine::refusal::Refusal>, String> {
        self.lane.walls.verify(&self.writer, &Publication::Nothing).await.map_err(shown)
    }

    /// The row of the command of the act at `place` removed outside the engine; the act's number in the wall is returned.
    async fn remove_command(&self, place: usize) -> Result<i64, String> {
        let record = self.record().await?;
        let act = record.acts().get(place).ok_or_else(|| String::from("no such act"))?;
        let pool: PgPool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await.map_err(shown)?;
        let (sql, values) = Query::delete()
            .from_table(CommandColumn::Table)
            .and_where(Expr::col(CommandColumn::Tx).eq(id_is(act.id())))
            .build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&pool).await.map_err(shown)?;
        if done.rows_affected() == 1 { Ok(act.sequence()) } else { Err(format!("the removal touched {} rows: {sql}", done.rows_affected())) }
    }
}

#[test]
fn deterministic_every_act_holds_the_command_that_made_it_whole_and_it_reads_back_as_it_was() -> Result<(), String> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let all = scene.all()?;
        if record.acts().len() != all.len() {
            return Err(format!("{} acts for {} commands: every command here makes an act", record.acts().len(), all.len()));
        }
        for (act, command) in record.acts().iter().zip(&all) {
            let held = act.stored().map_err(|_unkept| format!("act {} holds no command", act.id()))?;
            if held != engine::command::Command::encode(command).map_err(shown)?.as_slice() {
                return Err(format!("act {} holds other bytes than its command's", act.id()));
            }
            let again = engine::command::Command::decode(held).map_err(shown)?;
            if engine::command::Command::encode(&again).map_err(shown)? != held {
                return Err(format!("the command of act {} does not read back as it was", act.id()));
            }
            if again.transaction() != act.id() {
                return Err(String::from("a stored command names another transaction than its act"));
            }
        }
        // The refusal beside it: bytes that stop short, or go on, are no command.
        let first = record.acts().first().into_iter().flat_map(|act| act.stored()).next().ok_or_else(|| String::from("no act"))?;
        let short = first.get(..first.len().saturating_sub(1)).ok_or_else(|| String::from("no bytes"))?;
        let mut long = first.to_vec();
        long.push(0);
        if engine::command::Command::decode(short).is_ok() || engine::command::Command::decode(&long).is_ok() {
            return Err(String::from("bytes that stop short or go on were read as a command"));
        }
        Ok(())
    })
}

#[test]
fn deterministic_a_stored_command_run_again_gives_the_same_rows_and_roots() -> Result<(), String> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let found = scene.rerun(&record).await?;
        if found.is_empty() { Ok(()) } else { Err(format!("a clean wall run again differs: {found:?}")) }
    })
}

#[test]
fn deterministic_a_version_changed_outside_the_engine_is_a_finding_with_its_act() -> Result<(), String> {
    run(async {
        let scene = built().await?;
        let versions: Vec<VersionRow<base::mark::Read>> = scene.lane.walls.select(&scene.writer, &Read::<VersionRow<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let version = versions.last().ok_or_else(|| String::from("no version"))?;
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
        if named && found.iter().all(|finding| finding.act() == version.tx()) { Ok(()) } else { Err(format!("the changed version's act was not the one finding: {found:?}")) }
    })
}

#[test]
fn deterministic_a_command_changed_outside_the_engine_is_a_finding_with_its_act_and_the_row_stays_as_found() -> Result<(), String> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let act = record.acts().get(3).ok_or_else(|| String::from("no fourth act"))?;
        let held = act.stored().map_err(|_unkept| String::from("no command"))?;
        let cut = held.get(..held.len().saturating_sub(3)).ok_or_else(|| String::from("no bytes"))?.to_vec();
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
        if named && kept { Ok(()) } else { Err(format!("an unreadable command was not named with its act, or the row was overwritten: {found:?}")) }
    })
}

#[test]
fn deterministic_recovery_applies_the_stored_changes_and_reproduces_every_path() -> Result<(), String> {
    run(async {
        let scene = built().await?;
        let record = scene.record().await?;
        let (recovery, found) = record.recover().map_err(shown)?;
        // The units the wall holds: the first agent, the treasury and the two the scenario starts.
        if !found.is_empty() || recovery.acts() != record.acts().len() || recovery.units() != 4 {
            return Err(format!("recovery of a clean wall made {} units over {} acts and found {found:?}", recovery.units(), recovery.acts()));
        }
        // The refusal beside it: the path an act changed, changed outside the engine, is named with its act.
        let act = record.acts().get(FIRST_PATH).ok_or_else(|| String::from("no act of a path"))?.id();
        scene
            .tamper(
                Query::update()
                    .table(PathColumn::Table)
                    .value(PathColumn::Hash, Expr::val(Cell::Leaf([7_u8; 32]).value()))
                    .and_where(Expr::col(PathColumn::Tx).eq(id_is(act))),
            )
            .await?;
        let (_again, named) = scene.record().await?.recover().map_err(shown)?;
        if named.len() == 1 && named.iter().all(|finding| finding.act() == act && matches!(finding.difference(), Difference::Path { .. })) {
            Ok(())
        } else {
            Err(format!("a changed path was not named once with its act: {named:?}"))
        }
    })
}

#[test]
fn audited_a_command_row_removed_or_changed_outside_the_engine_is_named_by_the_seal_with_its_commit_and_table() -> Result<(), String> {
    run(async {
        // The clean wall beside it: its commands are sealed and the seal names nothing.
        let scene = built().await?;
        let clean = scene.verified().await?;
        if !clean.findings().is_empty() {
            return Err(format!("a clean wall names {:?}", clean.findings()));
        }
        // A command row removed alone: the commit that wrote it, in the commands table, and nothing else.
        let scene = built().await?;
        let commit = scene.remove_command(3).await?;
        let found = scene.verified().await?;
        if found.findings() != [seal::verify::Finding::<engine::refusal::Refusal>::RowRemoved { commit, table: SealTable::Commands }] {
            return Err(format!("a removed command row was not named alone with its commit: {:?}", found.findings()));
        }
        // A command row changed alone: its bytes cut short, named changed with its commit.
        let scene = built().await?;
        let record = scene.record().await?;
        let act = record.acts().get(3).ok_or_else(|| String::from("no fourth act"))?;
        let held = act.stored().map_err(|_unkept| String::from("no command"))?;
        let cut = held.get(..held.len().saturating_sub(3)).ok_or_else(|| String::from("no bytes"))?.to_vec();
        scene
            .tamper(
                Query::update()
                    .table(CommandColumn::Table)
                    .value(CommandColumn::Command, Expr::val(Cell::Bytes(cut).value()))
                    .and_where(Expr::col(CommandColumn::Tx).eq(id_is(act.id()))),
            )
            .await?;
        let found = scene.verified().await?;
        if found.findings() == [seal::verify::Finding::<engine::refusal::Refusal>::RowChanged { commit: act.sequence(), table: SealTable::Commands }] {
            Ok(())
        } else {
            Err(format!("a changed command row was not named alone with its commit: {:?}", found.findings()))
        }
    })
}
