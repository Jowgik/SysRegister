//! The refusal limit (Decided 2026-11-14b, A and B; founder-rulings.md: "we keep minimum log."): a refusal the agent's last
//! act already had, by the same operation and the same cause with no applied act of the agent between, is one repeat row,
//! sealed, with its command whole; it writes no transaction. Each check stands beside its full case: an applied act between,
//! or another cause, records the refusal in full. The seal names a repeat row changed or removed, and the determinism check
//! runs the repeats again to the same heads.

use crate::common::{Mounting as _, Lane, World, one, ok, refused, rows, run, shown};
use engine::bind::Param;
use engine::cause::Cause;
use engine::outcome::{Outcome, Repeated};
use engine::recorded::Record;
use engine::refusal::Refusal;
use engine::repeat::{RepeatColumn, RepeatRow};
use engine::writer::Writer;
use record::refusal::Refusal as RecordRefusal;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, Value};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use sqlx::postgres::PgPoolOptions;
use store::stored::Cell;
use store::transaction::Column as TransactionColumn;
use transaction::Header;
use seal::verify::Finding;

const OVERDRAW: Cause = Cause::Record(RecordRefusal::HoldingBelowZero);

/// The outcome must be a repeat of the refusal `first`, by `cause`.
fn repeated(got: Result<Outcome, Refusal>, first: base::id::Uuid, cause: Cause, what: &str) -> Result<Repeated, String> {
    match got {
        Ok(Outcome::Repeated(done)) if done.first() == first && done.cause() == cause => Ok(done),
        other => Err(format!("{what}: want a repeat of {first} by {cause:?}, got {other:?}")),
    }
}

async fn transactions(lane: &Lane, writer: &Writer) -> Result<usize, String> {
    Ok(rows::<Header<engine::cause::Cause, base::mark::Read>>(&lane.walls, writer, TransactionColumn::Table).await?.len())
}

async fn repeats(lane: &Lane, writer: &Writer) -> Result<Vec<RepeatRow<base::mark::Read>>, String> {
    rows::<RepeatRow<base::mark::Read>>(&lane.walls, writer, RepeatColumn::Table).await
}

/// A wall with its treasury and a unit that may not go below zero and holds nothing.
async fn scene() -> Result<(World, Lane, Writer, base::id::Uuid), String> {
    let mut world = World::mounting();
    let (lane, writer) = one(&mut world).await?;
    let unit = world.began(&writer, World::sides(false, true), 0, "a unit that holds nothing").await?;
    Ok((world, lane, writer, unit))
}

#[test]
fn limit_a_refusal_repeated_by_its_agent_is_one_repeat_row_and_no_second_transaction() -> Result<(), String> {
    run(async {
        let (world, lane, writer, unit) = scene().await?;
        let first = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the first overdraw")?;
        let before = transactions(&lane, &writer).await?;
        let second = repeated(writer.apply(world.change(unit, -5)?).await, first.transaction(), OVERDRAW, "the second overdraw")?;
        let third = repeated(writer.apply(world.change(unit, -7)?).await, first.transaction(), OVERDRAW, "the third overdraw")?;
        if transactions(&lane, &writer).await? != before {
            return Err(String::from("a repeated refusal wrote a transaction"));
        }
        let held = repeats(&lane, &writer).await?;
        let triggers: Vec<_> = held.iter().map(RepeatRow::trigger).collect();
        if held.len() != 2 || !triggers.contains(&second.trigger()) || !triggers.contains(&third.trigger()) {
            return Err(format!("two repeats left {} repeat rows: {held:?}", held.len()));
        }
        if held.iter().any(|row| row.first() != first.transaction()) {
            return Err(String::from("a repeat row names another first refusal"));
        }
        let report = lane.walls.verify(&writer, &Publication::Nothing).await.map_err(shown)?;
        if !report.findings().is_empty() {
            return Err(format!("a wall with repeats has findings: {:?}", report.findings()));
        }
        Ok(())
    })
}

#[test]
fn limit_an_applied_act_of_the_agent_between_records_the_next_refusal_in_full() -> Result<(), String> {
    run(async {
        let (world, lane, writer, unit) = scene().await?;
        let first = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the first overdraw")?;
        ok(writer.apply(world.change(unit, 3)?).await, "a deposit between")?;
        let again = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the overdraw after the deposit")?;
        if again.transaction() == first.transaction() || !repeats(&lane, &writer).await?.is_empty() {
            return Err(String::from("a refusal after an applied act was taken for a repeat"));
        }
        Ok(())
    })
}

#[test]
fn limit_another_cause_is_recorded_in_full() -> Result<(), String> {
    run(async {
        let (world, lane, writer, unit) = scene().await?;
        let _first = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the overdraw")?;
        let starting = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&starting)?).await, "a start")?;
        let restart = Cause::Record(RecordRefusal::UnitAlreadyStarted);
        let _restarted = refused(writer.apply(world.starts(&starting)?).await, restart, "the restart")?;
        let _overdraw = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the overdraw after another cause")?;
        if !repeats(&lane, &writer).await?.is_empty() {
            return Err(String::from("a refusal by another cause was taken for a repeat"));
        }
        Ok(())
    })
}

/// One statement from a superuser outside the engine, built by sea-query.
async fn tampered(url: &str, sql: String, values: Vec<Value>) -> Result<(), String> {
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await.map_err(shown)?;
    let mut query = sqlx::query(&sql);
    for value in values {
        query = Param::of(value).map_err(shown)?.bind(query);
    }
    let done = query.execute(&pool).await.map_err(shown)?;
    if done.rows_affected() == 0 { Err(format!("the tampering touched no row: {sql}")) } else { Ok(()) }
}

#[test]
fn sealed_a_changed_repeat_row_is_named_by_its_block_and_its_removal_refused_by_the_store() -> Result<(), String> {
    run(async {
        let (world, lane, writer, unit) = scene().await?;
        let first = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the first overdraw")?;
        let second = repeated(writer.apply(world.change(unit, -5)?).await, first.transaction(), OVERDRAW, "the repeat")?;
        let trigger = Expr::col(RepeatColumn::Trigger).eq(Expr::val(Cell::Id(second.trigger()).value()));
        let (sql, values) = Query::update().table(RepeatColumn::Table).value(RepeatColumn::Time, Expr::val(Cell::Time(1).value())).and_where(trigger.clone()).to_owned().build(PostgresQueryBuilder);
        tampered(&lane.url, sql, values.0).await?;
        let changed = lane.walls.verify(&writer, &Publication::Nothing).await.map_err(shown)?;
        if !changed.findings().iter().any(|finding| matches!(finding, Finding::<engine::refusal::Refusal>::RowChanged { table: SealTable::Repeats, .. })) {
            return Err(format!("a changed repeat row is not named: {:?}", changed.findings()));
        }
        // Its block names it by a reference, so the store refuses its removal while the block stands (23503).
        let (sql, values) = Query::delete().from_table(RepeatColumn::Table).and_where(trigger).to_owned().build(PostgresQueryBuilder);
        match tampered(&lane.url, sql, values.0).await {
            Err(refused) if refused.contains("23503") => Ok(()),
            other => Err(format!("the removal of a sealed repeat row: want the store's refusal 23503, got {other:?}")),
        }
    })
}

#[test]
fn deterministic_a_record_with_repeats_runs_again_to_the_same_heads() -> Result<(), String> {
    run(async {
        let (world, lane, writer, unit) = scene().await?;
        let first = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the first overdraw")?;
        let _second = repeated(writer.apply(world.change(unit, -5)?).await, first.transaction(), OVERDRAW, "the repeat")?;
        ok(writer.apply(world.change(unit, 4)?).await, "a deposit")?;
        let record = Record::read(&lane.walls, &writer).await.map_err(shown)?;
        let other = lane.sharing().await?;
        let found = record.check(&other.walls).await.map_err(shown)?;
        if !found.is_empty() {
            return Err(format!("the re-run of a record with a repeat differs: {found:?}"));
        }
        Ok(())
    })
}

#[test]
fn limit_a_repeats_custom_key_stays_used_the_same_ask_answered_as_recorded_another_refused() -> Result<(), String> {
    run(async {
        let (world, lane, writer, unit) = scene().await?;
        let first = refused(writer.apply(world.change(unit, -5)?).await, OVERDRAW, "the first overdraw")?;
        let treasury = world.treasury()?;
        let signed = |minor: i64| -> Result<engine::command::Command, String> {
            let signer = world.claimed(world.origin_key()?, base::id::issue(), Some("the repeat's key"))?;
            engine::command::Command::new(signer, String::from("change"), vec![world.path(minor, treasury, unit)?]).map_err(shown)
        };
        let ask = signed(-5)?;
        let repeat = repeated(writer.apply(ask.clone()).await, first.transaction(), OVERDRAW, "the repeat under its key")?;
        let before = (transactions(&lane, &writer).await?, repeats(&lane, &writer).await?.len());
        match writer.apply(ask).await {
            Ok(Outcome::Repeated(again)) if again == repeat => {}
            other => return Err(format!("the same ask under the repeat's key: want its recorded repeat, got {other:?}")),
        }
        if (transactions(&lane, &writer).await?, repeats(&lane, &writer).await?.len()) != before {
            return Err(String::from("the same ask under a used key wrote a row"));
        }
        let used = Cause::Trigger(trigger::refusal::Refusal::CustomKeyUsedForAnotherAsk);
        let _other = refused(writer.apply(signed(3)?).await, used, "another ask under the repeat's key")?;
        Ok(())
    })
}
