//! Enforced (bar 3) and audited (bar 4) at the failure of a row (design.md section 11, founder-rulings.md#hash-and-seal,
//! "ok. B."): a row that fails its tag or its seal holds out the units of its act, named with the act, each refused with its own
//! code until restored; the rest of the wall writes. A tampering is done as a superuser, outside the engine, with statements
//! sea-query builds.

use crate::common::{Failure, Mounting as _, World, applied, ok, one, refused, rows, run};
use engine::cause::{Cause, Held};
use base::id::Uuid;
use record::start::Start;
use store::record::start::StartColumn;
use store::stored::Cell;
use engine::bind::Param;
use engine::refusal::Refusal;
use engine::sealing::held::Why;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, Value};
use sqlx::postgres::PgPoolOptions;

/// The statement run as a superuser outside the engine, which must change a row.
async fn outside(url: &str, sql: String, values: Vec<Value>) -> Result<(), Failure> {
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await?;
    let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
    for value in values {
        query = Param::of(value)?.bind(query);
    }
    let done = query.execute(&pool).await?;
    if done.rows_affected() == 0 { Err(Failure::missing("row the tampering touched", &sql)) } else { Ok(()) }
}

/// The may-owe side of the unit's start set to `owe`, outside the engine.
async fn sides_set(url: &str, unit: Uuid, owe: bool) -> Result<(), Failure> {
    let (sql, values) = Query::update()
        .table(StartColumn::Table)
        .value(StartColumn::Owe, Expr::val(Cell::Int(if owe { record::value::Permit::Allowed } else { record::value::Permit::Refused }.number()).value()))
        .and_where(Expr::col(StartColumn::Unit).eq(Expr::val(Cell::Id(unit).value())))
        .build(PostgresQueryBuilder);
    outside(url, sql, values.0).await
}

#[test]
fn enforced_a_row_that_fails_its_tag_holds_out_the_units_of_its_act_and_the_rest_of_the_wall_writes_until_it_is_restored() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (start_a, a) = world.start(World::sides(false, true))?;
        let started = applied(writer.apply(start_a).await, "a is started")?;
        let b = world.began(&writer, World::sides(true, true), 50, "b is started and given 50").await?;
        ok(writer.apply(world.change(a, 100)?).await, "a is given 100 before the tampering")?;
        let clean = writer.held().await?;
        if !clean.is_empty() {
            return Err(Failure::unequal("the units a clean wall holds out", "none", &clean));
        }
        // The start row of a is changed around the engine: its tag no longer holds.
        sides_set(&lane.url, a, true).await?;
        match lane.walls.select::<Start<base::mark::Read>>(&writer, &engine::read::Read::<Start<base::mark::Read>>::of()?).await {
            Err(Refusal::RowTagFailed) => {}
            other => return Err(Failure::unrefused(&Refusal::RowTagFailed, &other).within("a read of the changed row")),
        }
        // The writer decides from its memory and does not re-read tags (founder-rulings.md#hash-and-seal, 2026-11-13 "B"): the
        // changed row is caught at the next audit, and the units of the act that made the row are held out from then on.
        let audited = writer.restore().await?;
        if audited.iter().map(engine::sealing::held::HeldUnit::unit).collect::<Vec<Uuid>>() != vec![a] {
            return Err(Failure::unequal("the units the audit of the changed row holds out", &[a], &audited));
        }
        let _refused = refused(writer.apply(world.change(a, 1)?).await, &Cause::Held(Held::UnitHeldOut), "a command on a held unit")?;
        let held = writer.held().await?;
        let [only] = held.as_slice() else {
            return Err(Failure::unequal("the units held out, exactly the one of the failing act", &[a], &held));
        };
        if only.unit() != a || only.act() != started.transaction() || *only.why() != Why::TagFailed {
            return Err(Failure::unequal("the held unit, with the act of its start and why", &(a, started.transaction(), Why::TagFailed), only));
        }
        // Beside the refusal: a command that does not touch a unit held out writes, and a second one on the held unit is refused again.
        ok(writer.apply(world.change(b, 1)?).await, "b, which no failing row touches, is written")?;
        let _refused_again = refused(writer.apply(world.change(a, 1)?).await, &Cause::Held(Held::UnitHeldOut), "a second command on the held unit")?;
        // Restored: the row is given back its value outside the engine, and the wall is asked to restore.
        sides_set(&lane.url, a, false).await?;
        let still = writer.restore().await?;
        if !still.is_empty() {
            return Err(Failure::unequal("the units held out once the row is restored", "none", &still));
        }
        ok(writer.apply(world.change(a, 1)?).await, "a is written once restored")?;
        let starts: Vec<Start<base::mark::Read>> = rows(&lane.walls, &writer, StartColumn::Table).await?;
        if starts.iter().any(|start| start.unit() == a) { Ok(()) } else { Err(Failure::unequal("the starts read after the restore, a's among them", &a, &starts)) }
    })
}

#[test]
fn enforced_a_second_engine_opening_the_wall_holds_out_the_units_of_a_failing_act_when_it_audits() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (start_a, a) = world.start(World::sides(false, true))?;
        ok(writer.apply(start_a).await, "a is started")?;
        let b = world.began(&writer, World::sides(true, true), 5, "b is started and given 5").await?;
        sides_set(&lane.url, a, true).await?;
        // A second engine opens the wall: it gets a writer although a row of the wall fails its tag (design.md section 11), and
        // its audit names the units of the failing act.
        let header = crate::common::recorded(&lane.walls, &writer).await?;
        let service: std::sync::Arc<dyn engine::keys::KeyService> = lane.keys.clone();
        let second = engine::walls::Walls::connect(&lane.url, 4, service, crate::common::unsigned()).await?;
        let reopened = second.open(&header, engine::writer::Clock::System).await?;
        let held = reopened.restore().await?;
        if held.iter().map(engine::sealing::held::HeldUnit::unit).collect::<Vec<Uuid>>() != vec![a] {
            return Err(Failure::unequal("the units a second engine holds out", &[a], &held));
        }
        let _refused = refused(reopened.apply(world.change(a, 1)?).await, &Cause::Held(Held::UnitHeldOut), "the reopened wall on a held unit")?;
        ok(reopened.apply(world.change(b, 1)?).await, "the reopened wall writes b")
    })
}

#[test]
fn enforced_a_wall_whose_memory_rows_fail_their_tag_still_gets_a_writer_and_holds_out_the_first_agent() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let b = world.began(&writer, World::sides(true, true), 5, "b is started and given 5").await?;
        // The grant nodes of the founding act are changed around the engine: the writer loads them into its memory.
        let (sql, values) = Query::update()
            .table(store::grant::Column::Table)
            .value(store::grant::Column::Operation, Expr::val(Cell::Int(1).value()))
            .build(PostgresQueryBuilder);
        outside(&lane.url, sql, values.0).await?;
        let header = crate::common::recorded(&lane.walls, &writer).await?;
        let service: std::sync::Arc<dyn engine::keys::KeyService> = lane.keys.clone();
        let second = engine::walls::Walls::connect(&lane.url, 4, service, crate::common::unsigned()).await?;
        let reopened = second.open(&header, engine::writer::Clock::System).await?;
        let held = reopened.held().await?;
        if !held.iter().any(|unit| unit.unit() == world.agent) {
            return Err(Failure::unequal("the units held out, the first agent, whose founding act wrote the changed grants, among them", &world.agent, &held));
        }
        // The grants the memory could not use are not used: the gate finds the first agent holding none, so its command is a
        // recorded refusal and never applied.
        match reopened.apply(world.change(b, 1)?).await {
            Ok(engine::outcome::Outcome::Refused(_)) => Ok(()),
            other => Err(Failure::unequal("a command on grants whose rows fail their tag", "a recorded refusal", &other)),
        }
    })
}
