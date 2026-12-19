//! The ceilings of one act (Decided 2026-11-15d, 1 and 2026-11-15e, 2; transaction::ceiling): for paths, facts, memberships and
//! starts, an act one over
//! its ceiling is refused with its own code and writes nothing but its refusal (atomic, bar 7), and an act at its ceiling, on
//! the same wall and units, applies (correct, bar 5: the good case beside the refusal).

use crate::act_size::{Kind, act, wall_for};
use crate::common::{Lane, applied, count, lane_of, refused, run, shown};
use engine::cause::Cause;
use engine::writer::Writer;
use transaction::ceiling;
use transaction::refusal::Refusal as TransactionRefusal;

/// The rows an act's own record writes, by table: units, versions, facts, holdings, paths, memberships and transaction facts.
async fn record_rows(lane: &Lane, writer: &Writer) -> Result<[i64; 7], String> {
    Ok([
        count(&lane.walls, writer, store::record::start::StartColumn::Table).await?,
        count(&lane.walls, writer, store::record::state::VersionColumn::Table).await?,
        count(&lane.walls, writer, store::record::fact::FactColumn::Table).await?,
        count(&lane.walls, writer, store::record::value::HoldingColumn::Table).await?,
        count(&lane.walls, writer, store::transaction::path::Column::Table).await?,
        count(&lane.walls, writer, store::node::change::Column::Table).await?,
        count(&lane.walls, writer, store::transaction::fact::Column::Table).await?,
    ])
}

/// One act of `kind` one over `limit` refused with `over` and writing nothing but its refusal, then one at `limit` applied.
async fn held_at(kind: Kind, limit: usize, over: TransactionRefusal) -> Result<(), String> {
    let lane = lane_of(16).await?;
    let beyond = limit.checked_add(1).ok_or_else(|| String::from("a ceiling past usize"))?;
    let (world, writer, units, node) = wall_for(&lane, kind.clone(), beyond).await?;
    let rows = record_rows(&lane, &writer).await?;
    let transactions = count(&lane.walls, &writer, store::transaction::Column::Table).await?;
    let _refusal = refused(writer.apply(act(&world, kind.clone(), &units, node.as_ref(), 0)?).await, Cause::Transaction(over), "one over the ceiling")?;
    if record_rows(&lane, &writer).await? != rows {
        return Err(format!("an act of {beyond} {kind:?}, one over its ceiling, wrote rows of its record"));
    }
    if Some(count(&lane.walls, &writer, store::transaction::Column::Table).await?) != transactions.checked_add(1) {
        return Err(String::from("the refused act wrote no refusal, or more than one transaction"));
    }
    let at = units.get(..limit).ok_or_else(|| String::from("fewer units than the ceiling"))?;
    let _done = applied(writer.apply(act(&world, kind.clone(), at, node.as_ref(), 2)?).await, "an act at its ceiling")?;
    if record_rows(&lane, &writer).await? == rows { Err(format!("an act of {limit} {kind:?} at its ceiling wrote no row of its record")) } else { Ok(()) }
}

#[test]
fn atomic_an_act_one_path_over_its_ceiling_is_refused_with_jg519_and_one_at_it_applies() -> Result<(), String> {
    run(held_at(Kind::Paths, ceiling::PATHS, TransactionRefusal::PathsOverCeiling))
}

#[test]
fn atomic_an_act_one_fact_over_its_ceiling_is_refused_with_jg520_and_one_at_it_applies() -> Result<(), String> {
    run(held_at(Kind::Facts, ceiling::FACTS, TransactionRefusal::FactsOverCeiling))
}

#[test]
fn atomic_an_act_one_membership_over_its_ceiling_is_refused_with_jg521_and_one_at_it_applies() -> Result<(), String> {
    run(held_at(Kind::Memberships, ceiling::MEMBERSHIPS, TransactionRefusal::MembershipsOverCeiling))
}

#[test]
fn atomic_an_act_one_start_over_its_ceiling_is_refused_with_jg522_and_one_at_it_applies() -> Result<(), String> {
    run(held_at(Kind::Starts, ceiling::STARTS, TransactionRefusal::StartsOverCeiling))
}

#[test]
fn correct_the_ceilings_refuse_in_the_order_paths_facts_memberships_starts_and_count_at_each_limit() -> Result<(), String> {
    let at = ceiling::Within::of(ceiling::PATHS, ceiling::FACTS, ceiling::MEMBERSHIPS, ceiling::STARTS).map_err(shown)?;
    if (at.paths(), at.facts(), at.memberships(), at.starts()) != (ceiling::PATHS, ceiling::FACTS, ceiling::MEMBERSHIPS, ceiling::STARTS) {
        return Err(format!("the counts at the ceilings are not held as given: {at:?}"));
    }
    let past = |limit: usize| limit.checked_add(1).ok_or_else(|| String::from("a ceiling past usize"));
    let cases = [
        (past(ceiling::PATHS)?, past(ceiling::FACTS)?, past(ceiling::MEMBERSHIPS)?, past(ceiling::STARTS)?, TransactionRefusal::PathsOverCeiling),
        (ceiling::PATHS, past(ceiling::FACTS)?, past(ceiling::MEMBERSHIPS)?, past(ceiling::STARTS)?, TransactionRefusal::FactsOverCeiling),
        (ceiling::PATHS, ceiling::FACTS, past(ceiling::MEMBERSHIPS)?, past(ceiling::STARTS)?, TransactionRefusal::MembershipsOverCeiling),
        (ceiling::PATHS, ceiling::FACTS, ceiling::MEMBERSHIPS, past(ceiling::STARTS)?, TransactionRefusal::StartsOverCeiling),
    ];
    for (paths, facts, memberships, starts, want) in cases {
        match ceiling::Within::of(paths, facts, memberships, starts) {
            Err(got) if got == want => {}
            other => return Err(format!("{paths} paths, {facts} facts, {memberships} memberships, {starts} starts: want {want:?} ({}), got {other:?}", want.code())),
        }
    }
    Ok(())
}
