//! The checks of the one trigger kind: its class number, its body as written and read back, what its constructors refuse, and its
//! declaration through the real `Writer` (applied for a signed origin, refused where the statement is made for a caused one, and
//! held across a restart of the writer).

use crate::shared::{ok, rows, run, shown, founded, founded_restartable, Lane, World};
use base::id;
use engine::cause::Cause;
use engine::recorded::Record;
use engine::refusal::Refusal;
use engine::timed::{KindStatement, refusal::Refusal as TimedRefusal};
use engine::writer::Clock;
use unit::records::Sensitivity;
use unit::refusal::Refusal as UnitRefusal;
use unit::shelf::{Class, Shelf};
use unit::triggers::{Call, Due, Origin, Trigger};

/// A time after 1970, in microseconds.
const LATER: i64 = 4_102_444_800_000_000;

fn call() -> Result<Call, String> {
    Call::new("sales.order.create", 2, id::issue(), "amount", &[("amount", id::issue())]).map_err(shown)
}

/// One body of each origin, each stating two facts.
fn bodies() -> Result<Vec<Trigger>, String> {
    let (first, second) = (id::issue(), id::issue());
    let origins = [Origin::Signed, Origin::scheduled("Order", Due::period(LATER, 1_000_000).map_err(shown)?, call()?).map_err(shown)?, Origin::reacting("Entity", call()?).map_err(shown)?];
    let mut made = Vec::new();
    for origin in origins {
        made.push(Trigger::new(origin).with(first, Sensitivity::NotSensitive).map_err(shown)?.with(second, Sensitivity::Sensitive).map_err(shown)?);
    }
    Ok(made)
}

#[test]
fn correct_the_trigger_atom_has_one_class_numbered_6_and_the_numbers_of_the_two_retired_classes_name_none() -> Result<(), String> {
    if Class::Trigger.number() != 6 {
        return Err(format!("the trigger class is {}, not 6", Class::Trigger.number()));
    }
    match (Class::from_number(6), Class::from_number(7), Class::from_number(8)) {
        (Ok(Class::Trigger), Err(UnitRefusal::ClassUnknown), Err(UnitRefusal::ClassUnknown)) => Ok(()),
        other => Err(format!("classes 6, 7 and 8: want Trigger and two unknown, got {other:?}")),
    }
}

#[test]
fn correct_a_trigger_body_of_each_origin_is_read_back_as_written_with_its_facts_and_its_call() -> Result<(), String> {
    let wall = id::issue();
    for body in bodies()? {
        let (_shelf, held) = Shelf::<Trigger>::of(wall).declared("kind", body.clone()).map_err(shown)?;
        let read = crate::shared::read_trigger(held.class().number(), "kind", 1, &held.encoded()).map_err(shown)?;
        if read.body() != &body || read.class().number() != 6 {
            return Err(format!("read back {:?}, not {body:?}", read.body()));
        }
    }
    Ok(())
}

#[test]
fn enforced_a_trigger_body_refuses_a_period_below_one_a_time_before_1970_a_version_below_one_a_fact_twice_and_a_body_cut_short() -> Result<(), String> {
    match Due::period(LATER, 0) {
        Err(UnitRefusal::Unsatisfiable) => {}
        other => return Err(format!("a period of 0: want Unsatisfiable, got {other:?}")),
    }
    match Due::period(-1, 1) {
        Err(UnitRefusal::Unit(_)) => {}
        other => return Err(format!("a first time before 1970: want the abstract unit's refusal, got {other:?}")),
    }
    match Call::new("sales.order.create", 0, id::issue(), "amount", &[("amount", id::issue())]) {
        Err(UnitRefusal::Record(_)) => {}
        other => return Err(format!("a call at version 0: want the record unit's refusal, got {other:?}")),
    }
    let attribute = id::issue();
    match Trigger::new(Origin::Signed).with(attribute, Sensitivity::NotSensitive).map_err(shown)?.with(attribute, Sensitivity::Sensitive) {
        Err(UnitRefusal::AttributeRepeated) => {}
        other => return Err(format!("a fact twice: want AttributeRepeated, got {other:?}")),
    }
    let held = Shelf::<Trigger>::of(id::issue()).declared("kind", Trigger::new(Origin::Signed)).map_err(shown)?.1;
    let cut = held.encoded().into_iter().take(2).collect::<Vec<u8>>();
    match crate::shared::read_trigger(held.class().number(), "kind", 1, &cut) {
        Err(UnitRefusal::Unit(base::refusal::Refusal::BodyMalformed)) => Ok(()),
        other => Err(format!("a body cut short: want BodyMalformed, got {other:?}")),
    }
}

#[test]
fn enforced_a_statement_of_a_blank_or_a_long_name_is_refused_with_its_code_and_a_caused_origin_is_stated() -> Result<(), String> {
    // A scheduled and a reacting origin are both stated: each fires (the retired JG1410 refused the scheduled one).
    for body in bodies()?.into_iter().skip(1) {
        let _built = KindStatement::new("follow", body).map_err(shown)?;
    }
    let signed = Trigger::new(Origin::Signed);
    match KindStatement::new("   ", signed.clone()) {
        Err(Refusal::Timed(TimedRefusal::KindNameBlank)) => {}
        other => return Err(format!("a blank name: want JG790, got {other:?}")),
    }
    match KindStatement::new(&"n".repeat(162), signed) {
        Err(Refusal::Timed(TimedRefusal::KindNameTooLong)) => Ok(()),
        other => Err(format!("a name of 162 bytes: want JG791, got {other:?}")),
    }
}

#[test]
fn correct_a_signed_trigger_kind_is_declared_by_an_act_and_a_second_version_of_it_after_it() -> Result<(), String> {
    run(async {
        let (_lane, world, writer) = founded(Clock::Hand).await?;
        let state = world.state;
        ok(writer.apply(world.declares(World::signed("signed", &[state])?).await?).await, "declares the kind")?;
        ok(writer.apply(world.declares(World::signed("signed", &[])?).await?).await, "declares its second version")
    })
}

#[test]
fn deterministic_a_writer_started_again_reads_the_declared_kinds_from_the_record_and_the_record_replays_to_the_same_rows() -> Result<(), String> {
    run(async {
        let (lane, world, writer, again) = founded_restartable(Clock::Hand).await?;
        ok(writer.apply(world.declares(World::signed("signed", &[world.state])?).await?).await, "declares the kind")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let header = headers.first().ok_or_else(|| String::from("the wall holds no transaction"))?;
        let _closed = writer.close().await.map_err(shown)?;
        let walls = again.walls(&lane).await?;
        let restarted = walls.open(header, Clock::Hand).await.map_err(shown)?;
        ok(restarted.apply(world.declares(World::signed("signed", &[])?).await?).await, "declares a version of the kind after the restart")?;
        let record = Record::read(&walls, &restarted).await.map_err(shown)?;
        let other: Lane = lane.sharing().await?;
        let found = record.check(&other.walls).await.map_err(shown)?;
        if found.is_empty() { Ok(()) } else { Err(format!("the replay differs from the record: {found:?}")) }
    })
}
